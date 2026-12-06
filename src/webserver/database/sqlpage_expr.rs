//! Expressions evaluated by `SQLPage` instead of the database.
//!
//! The input type records whether an expression may read values from a
//! returned database row. The expression implementation and evaluator remain
//! shared between standalone and per-row expressions.

use std::borrow::Cow;

use anyhow::Context as _;
use serde_json::Value;
use sqlparser::tokenizer::Span;

use super::diagnostic::{FunctionFailure, SqlLocation, SqlSource};
use super::execute_queries::DbConn;
use super::sqlpage_functions::functions::SqlPageFunctionName;
use crate::webserver::http_request_info::ExecutionContext;

/// An expression evaluated by `SQLPage`.
///
/// Nodes are not shared automatically because function calls may be
/// effectful. `Input` identifies values supplied by the evaluation site.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SqlPageExpr<Input> {
    Literal(Value),
    Variable(VariableRef),
    Input(Input),
    Call {
        call: FunctionCall,
        arguments: Box<[Self]>,
    },
    Concat {
        arguments: Box<[Self]>,
        null_behavior: ConcatNullBehavior,
    },
    Coalesce(Box<[Self]>),
    JsonObject(Box<[(JsonObjectKey<Input>, Self)]>),
    JsonArray(Box<[Self]>),
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct FunctionCall {
    pub(super) function: SqlPageFunctionName,
    pub(super) name_span: Span,
}

impl PartialEq for FunctionCall {
    fn eq(&self, other: &Self) -> bool {
        // The source location is metadata. It has no effect on evaluation.
        self.function == other.function
    }
}

impl Eq for FunctionCall {}

#[derive(Debug)]
pub(crate) struct JsonObjectKey<Input> {
    pub(super) expression: SqlPageExpr<Input>,
    pub(super) span: Span,
}

impl<Input: PartialEq> PartialEq for JsonObjectKey<Input> {
    fn eq(&self, other: &Self) -> bool {
        self.expression == other.expression
    }
}

impl<Input: Eq> Eq for JsonObjectKey<Input> {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConcatNullBehavior {
    IgnoreNull,
    PropagateNull,
}

/// Uninhabited input type for expressions that cannot read a database row.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum NoRowInput {}

/// Identifies one private value projected by the database for `SQLPage`.
///
/// The index is private and this type is intentionally not `Clone` or `Copy`.
#[derive(Debug)]
pub(crate) struct RowInputId {
    index: usize,
    span: Span,
}

impl RowInputId {
    pub(super) fn new(index: usize, span: Span) -> Self {
        Self { index, span }
    }

    pub(super) fn index(&self) -> usize {
        self.index
    }
}

impl PartialEq for RowInputId {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index
    }
}

impl Eq for RowInputId {}

/// An expression that can be evaluated without a returned database row.
pub(crate) type StandaloneExpr = SqlPageExpr<NoRowInput>;

/// An expression evaluated once for each returned database row.
pub(crate) type RowExpr = SqlPageExpr<RowInputId>;

#[derive(Debug, PartialEq, Eq)]
/// A reference to request or previously assigned `SQLPage` state.
pub(crate) struct VariableRef {
    pub name: String,
    pub source: VariableSource,
}

#[derive(Debug, PartialEq, Eq)]
/// Lookup precedence implied by `SQLPage`'s three variable syntaxes.
pub(crate) enum VariableSource {
    /// Read only from URL parameters (`?name`).
    Url,
    /// Prefer a `SET` value, then read a URL parameter (`$name`).
    SetOrUrl,
    /// Prefer a `SET` value, then read a form field (`:name`).
    SetOrForm,
}

/// A possibly borrowed value produced by `SQLPage` expression evaluation.
pub(crate) enum SqlPageValue<'a> {
    Null,
    Text(Cow<'a, str>),
    /// A number, boolean, array, or object.
    Json(Cow<'a, Value>),
}

impl<'a> SqlPageValue<'a> {
    pub(crate) fn into_function_argument(self) -> Option<Cow<'a, str>> {
        match self {
            Self::Null => None,
            Self::Text(text) => Some(text),
            Self::Json(value) => Some(Cow::Owned(value.to_string())),
        }
    }

    pub(crate) fn into_json(self) -> Value {
        match self {
            Self::Null => Value::Null,
            Self::Text(Cow::Borrowed(text)) => Value::String(text.to_owned()),
            Self::Text(Cow::Owned(text)) => Value::String(text),
            Self::Json(Cow::Borrowed(value)) => value.clone(),
            Self::Json(Cow::Owned(value)) => value,
        }
    }
}

/// Supplies external inputs to a `SQLPage` expression.
pub(crate) trait ExprInputs<Input> {
    fn take(&mut self, input: &Input) -> anyhow::Result<SqlPageValue<'static>>;
}

/// Input provider for standalone expressions.
pub(crate) struct NoInputs;

impl ExprInputs<NoRowInput> for NoInputs {
    fn take(&mut self, input: &NoRowInput) -> anyhow::Result<SqlPageValue<'static>> {
        match *input {}
    }
}

/// Private values decoded from one returned database row.
pub(crate) struct RowInputs(Vec<Option<Value>>);

impl RowInputs {
    pub(crate) fn new(values: Vec<Value>) -> Self {
        Self(values.into_iter().map(Some).collect())
    }
}

impl ExprInputs<RowInputId> for RowInputs {
    fn take(&mut self, input: &RowInputId) -> anyhow::Result<SqlPageValue<'static>> {
        let value = self
            .0
            .get_mut(input.index())
            .and_then(Option::take)
            .with_context(|| {
                format!(
                    "Row input {} is missing or was already consumed",
                    input.index()
                )
            })
            .map_err(|error| SqlLocation::at_span(error, input.span))?;
        Ok(value_to_sqlpage_value(value))
    }
}

fn value_to_sqlpage_value(value: Value) -> SqlPageValue<'static> {
    match value {
        Value::Null => SqlPageValue::Null,
        Value::String(text) => SqlPageValue::Text(Cow::Owned(text)),
        value => SqlPageValue::Json(Cow::Owned(value)),
    }
}

impl VariableRef {
    fn evaluate<'a>(&self, request: &'a ExecutionContext) -> SqlPageValue<'a> {
        use crate::webserver::request_variables::{LookupPolicy, VariableAccess, VariableValue};
        let policy = match self.source {
            VariableSource::Url => LookupPolicy::GetOnly,
            VariableSource::SetOrForm => LookupPolicy::SetThenPost,
            VariableSource::SetOrUrl => LookupPolicy::SetThenGet,
        };
        let variables = VariableAccess::new(
            &request.url_params,
            &request.post_variables,
            &request.set_variables,
        );
        match variables.lookup(&self.name, policy) {
            VariableValue::Missing | VariableValue::Null => SqlPageValue::Null,
            VariableValue::Text(value) => SqlPageValue::Text(value),
        }
    }
}

impl<Input> SqlPageExpr<Input> {
    /// Evaluates this expression from left to right.
    pub(crate) async fn evaluate<'a>(
        &'a self,
        request: &'a ExecutionContext,
        db_connection: &mut DbConn,
        inputs: &mut impl ExprInputs<Input>,
    ) -> anyhow::Result<SqlPageValue<'a>> {
        match self {
            Self::Literal(value) => Ok(match value {
                Value::Null => SqlPageValue::Null,
                Value::String(text) => SqlPageValue::Text(Cow::Borrowed(text)),
                value => SqlPageValue::Json(Cow::Borrowed(value)),
            }),
            Self::Variable(variable) => Ok(variable.evaluate(request)),
            Self::Input(input) => inputs.take(input).map(SqlPageValue::into_lifetime),
            Self::Call { call, arguments } => {
                let mut values = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    values.push(
                        Box::pin(argument.evaluate(request, db_connection, inputs))
                            .await?
                            .into_function_argument(),
                    );
                }
                let result = call
                    .function
                    .evaluate(request, db_connection, values)
                    .await
                    .map_err(|error| {
                        if SqlSource::is_attached_to(&error) {
                            return error;
                        }
                        let context = FunctionFailure {
                            function: call.function,
                            message: error.to_string(),
                            name_span: call.name_span,
                        };
                        error.context(context)
                    })?;
                Ok(result.map_or(SqlPageValue::Null, SqlPageValue::Text))
            }
            Self::Concat {
                arguments,
                null_behavior,
            } => {
                let mut result = String::new();
                for argument in arguments {
                    let value = Box::pin(argument.evaluate(request, db_connection, inputs)).await?;
                    match value.into_function_argument() {
                        Some(value) => result.push_str(&value),
                        None if *null_behavior == ConcatNullBehavior::PropagateNull => {
                            return Ok(SqlPageValue::Null);
                        }
                        None => {}
                    }
                }
                Ok(SqlPageValue::Text(Cow::Owned(result)))
            }
            Self::Coalesce(arguments) => {
                for argument in arguments {
                    let value = Box::pin(argument.evaluate(request, db_connection, inputs)).await?;
                    if !matches!(value, SqlPageValue::Null) {
                        return Ok(value);
                    }
                }
                Ok(SqlPageValue::Null)
            }
            Self::JsonObject(entries) => {
                let mut object = serde_json::Map::with_capacity(entries.len());
                for (key, value) in entries {
                    let name = Box::pin(key.expression.evaluate(request, db_connection, inputs))
                        .await?
                        .into_function_argument()
                        .context("JSON object keys cannot be NULL")
                        .map_err(|error| SqlLocation::at_span(error, key.span))?
                        .into_owned();
                    let value = Box::pin(value.evaluate(request, db_connection, inputs))
                        .await?
                        .into_json();
                    object.insert(name, value);
                }
                Ok(SqlPageValue::Json(Cow::Owned(Value::Object(object))))
            }
            Self::JsonArray(elements) => {
                let mut array = Vec::with_capacity(elements.len());
                for element in elements {
                    array.push(
                        Box::pin(element.evaluate(request, db_connection, inputs))
                            .await?
                            .into_json(),
                    );
                }
                Ok(SqlPageValue::Json(Cow::Owned(Value::Array(array))))
            }
        }
    }

    pub(crate) fn contains_function(&self, expected: SqlPageFunctionName) -> bool {
        match self {
            Self::Call { call, arguments } => {
                call.function == expected
                    || arguments
                        .iter()
                        .any(|argument| argument.contains_function(expected))
            }
            Self::Concat { arguments, .. }
            | Self::Coalesce(arguments)
            | Self::JsonArray(arguments) => arguments
                .iter()
                .any(|argument| argument.contains_function(expected)),
            Self::JsonObject(entries) => entries.iter().any(|(key, value)| {
                key.expression.contains_function(expected) || value.contains_function(expected)
            }),
            Self::Literal(_) | Self::Variable(_) | Self::Input(_) => false,
        }
    }
}

impl SqlPageValue<'static> {
    fn into_lifetime<'a>(self) -> SqlPageValue<'a> {
        match self {
            Self::Null => SqlPageValue::Null,
            Self::Text(text) => SqlPageValue::Text(text),
            Self::Json(value) => SqlPageValue::Json(value),
        }
    }
}

#[test]
fn missing_row_input_keeps_the_authored_expression_span() {
    use sqlparser::tokenizer::Location;

    let span = Span::new(Location::new(4, 3), Location::new(4, 12));
    let mut inputs = RowInputs::new(vec![]);
    let Err(error) = inputs.take(&RowInputId::new(0, span)) else {
        panic!("expected missing row input");
    };
    assert!(matches!(
        error.downcast_ref::<SqlLocation>(),
        Some(SqlLocation::TokenSpan(location)) if *location == span
    ));
}
