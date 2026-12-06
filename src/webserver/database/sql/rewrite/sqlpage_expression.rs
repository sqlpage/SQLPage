//! Recognition and construction of expressions evaluated by `SQLPage`.

use std::str::FromStr as _;

use anyhow::{Context as _, anyhow};
use serde_json::Value as JsonValue;
use sqlparser::ast::{
    BinaryOperator, Expr as SqlExpr, Function, FunctionArg, FunctionArgExpr, FunctionArgOperator,
    FunctionArgumentList, FunctionArguments, Ident, ObjectName, ObjectNamePart, Spanned, Value,
    ValueWithSpan,
};

use crate::webserver::database::diagnostic::SqlLocation;
use crate::webserver::database::sqlpage_expr::{
    FunctionCall, JsonObjectKey, NoRowInput, SqlPageExpr, StandaloneExpr, VariableRef,
    VariableSource,
};
use crate::webserver::database::sqlpage_functions::functions::SqlPageFunctionName;
use crate::webserver::database::{DbInfo, SupportedDatabase};

const SQLPAGE_FUNCTION_NAMESPACE: &str = "sqlpage";

/// Defines how an opaque database expression is represented when it crosses
/// into a SQLPage-owned expression.
pub(super) trait SqlPageExpressionContext {
    type Input;

    fn use_database_expr(
        &mut self,
        expression: SqlExpr,
    ) -> anyhow::Result<SqlPageExpr<Self::Input>>;
}

/// Rejects database inputs because no returned row is available.
pub(super) struct StandaloneContext;

impl SqlPageExpressionContext for StandaloneContext {
    type Input = NoRowInput;

    fn use_database_expr(&mut self, expression: SqlExpr) -> anyhow::Result<StandaloneExpr> {
        if let SqlExpr::Function(function) = &expression
            && let [ObjectNamePart::Identifier(name)] = function.name.0.as_slice()
        {
            return Err(SqlLocation::at_span(
                anyhow!(
                    "{} is not a supported sqlpage function and cannot be evaluated before the query",
                    name.value
                ),
                name.span,
            ));
        }
        Err(SqlLocation::at_span(
            anyhow!(
                "{expression} is a database expression, but its value is required before the query can run"
            ),
            expression.span(),
        ))
    }
}

#[derive(Clone, Copy)]
pub(super) enum EmulatedFunction {
    Concat,
    Coalesce,
    JsonObject,
    JsonArray,
}

/// Checks whether `SQLPage` can evaluate a selected value without a database row.
pub(super) fn is_static_simple_select_expression(expression: &SqlExpr) -> anyhow::Result<bool> {
    match expression {
        SqlExpr::Value(ValueWithSpan {
            value:
                Value::Boolean(_)
                | Value::Number(_, _)
                | Value::SingleQuotedString(_)
                | Value::Null
                | Value::Placeholder(_),
            ..
        }) => Ok(true),
        SqlExpr::Identifier(identifier) => Ok(variable_from_ident(identifier).is_some()),
        SqlExpr::Function(function) => {
            let sqlpage_function = recognize_sqlpage_function(function)?;
            let emulated = emulated_function(function);
            if sqlpage_function.is_none() && emulated.is_none() {
                return Ok(false);
            }
            let arguments = expression_arguments(
                function,
                matches!(emulated, Some(EmulatedFunction::JsonObject)),
            )?;
            for expression in arguments {
                if !is_static_simple_select_expression(expression)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        SqlExpr::BinaryOp {
            left,
            op: BinaryOperator::StringConcat,
            right,
        } => {
            Ok(is_static_simple_select_expression(left)?
                && is_static_simple_select_expression(right)?)
        }
        SqlExpr::Nested(expression) => is_static_simple_select_expression(expression),
        _ => Ok(false),
    }
}

pub(super) fn build_sqlpage_expr<Context: SqlPageExpressionContext>(
    database: &DbInfo,
    context: &mut Context,
    expression: SqlExpr,
) -> anyhow::Result<SqlPageExpr<Context::Input>> {
    match expression {
        SqlExpr::Value(ValueWithSpan { value, span }) => match value {
            Value::Placeholder(name) => Ok(SqlPageExpr::Variable(variable_from_placeholder(name))),
            Value::SingleQuotedString(text) => Ok(SqlPageExpr::Literal(JsonValue::String(text))),
            Value::Number(number, _) => Ok(SqlPageExpr::Literal(JsonValue::Number(
                number
                    .parse()
                    .context("Invalid numeric SQL literal")
                    .map_err(|error| SqlLocation::at_span(error, span))?,
            ))),
            Value::Boolean(value) => Ok(SqlPageExpr::Literal(JsonValue::Bool(value))),
            Value::Null => Ok(SqlPageExpr::Literal(JsonValue::Null)),
            _ => context.use_database_expr(SqlExpr::Value(ValueWithSpan { value, span })),
        },
        SqlExpr::Identifier(identifier) => variable_from_ident(&identifier)
            .map(SqlPageExpr::Variable)
            .map_or_else(
                || context.use_database_expr(SqlExpr::Identifier(identifier)),
                Ok,
            ),
        SqlExpr::Function(function) => {
            if let Some(call) = recognize_sqlpage_function(&function)? {
                let arguments = expression_arguments(&function, false)?
                    .into_iter()
                    .cloned()
                    .map(|argument| build_sqlpage_expr(database, context, argument))
                    .collect::<anyhow::Result<Vec<_>>>()?;
                Ok(SqlPageExpr::Call {
                    call,
                    arguments: arguments.into_boxed_slice(),
                })
            } else if let Some(kind) = emulated_function(&function) {
                build_emulated(kind, &function, database.database_type, |argument| {
                    build_sqlpage_expr(database, context, argument)
                })
            } else {
                context.use_database_expr(SqlExpr::Function(function))
            }
        }
        SqlExpr::BinaryOp {
            left,
            op: BinaryOperator::StringConcat,
            right,
        } => Ok(SqlPageExpr::Concat {
            arguments: vec![
                build_sqlpage_expr(database, context, *left)?,
                build_sqlpage_expr(database, context, *right)?,
            ]
            .into_boxed_slice(),
            null_behavior: database.database_type.concat_operator_null_behavior(),
        }),
        SqlExpr::Nested(expression) => build_sqlpage_expr(database, context, *expression),
        expression => context.use_database_expr(expression),
    }
}

pub(super) fn build_emulated<Input>(
    kind: EmulatedFunction,
    function: &Function,
    database: SupportedDatabase,
    build: impl FnMut(SqlExpr) -> anyhow::Result<SqlPageExpr<Input>>,
) -> anyhow::Result<SqlPageExpr<Input>> {
    let source_arguments =
        expression_arguments(function, matches!(kind, EmulatedFunction::JsonObject))?;
    let arguments = source_arguments
        .iter()
        .copied()
        .cloned()
        .map(build)
        .collect::<anyhow::Result<Vec<_>>>()?;
    Ok(match kind {
        EmulatedFunction::Concat => SqlPageExpr::Concat {
            arguments: arguments.into_boxed_slice(),
            null_behavior: database.concat_function_null_behavior(),
        },
        EmulatedFunction::Coalesce => SqlPageExpr::Coalesce(arguments.into_boxed_slice()),
        EmulatedFunction::JsonArray => SqlPageExpr::JsonArray(arguments.into_boxed_slice()),
        EmulatedFunction::JsonObject => {
            if !arguments.len().is_multiple_of(2) {
                return Err(SqlLocation::at_span(
                    anyhow!("JSON_OBJECT requires an even number of arguments"),
                    function.name.span(),
                ));
            }
            let mut arguments = arguments.into_iter().zip(source_arguments);
            let mut entries = Vec::with_capacity(arguments.len() / 2);
            while let Some((expression, original_key)) = arguments.next() {
                let key = JsonObjectKey {
                    expression,
                    span: original_key.span(),
                };
                let (value, _) = arguments.next().expect("argument count was checked");
                entries.push((key, value));
            }
            SqlPageExpr::JsonObject(entries.into_boxed_slice())
        }
    })
}

/// Recognizes and validates an unquoted `sqlpage.<name>` call.
pub(super) fn recognize_sqlpage_function(
    function: &Function,
) -> anyhow::Result<Option<FunctionCall>> {
    let Some(name) = sqlpage_function_ident(&function.name) else {
        return Ok(None);
    };
    if function.uses_odbc_syntax
        || !matches!(function.parameters, FunctionArguments::None)
        || function.filter.is_some()
        || function.null_treatment.is_some()
        || function.over.is_some()
        || !function.within_group.is_empty()
    {
        return Err(SqlLocation::at_span(
            anyhow!(
                "Modifiers are not supported on SQLPage function {}",
                function.name
            ),
            name.span,
        ));
    }
    let FunctionArguments::List(FunctionArgumentList {
        duplicate_treatment: None,
        clauses,
        ..
    }) = &function.args
    else {
        return Err(at_function(
            anyhow!(
                "Unsupported argument syntax for SQLPage function {}",
                function.name
            ),
            function,
            &function.args,
        ));
    };
    if let Some(clause) = clauses.first() {
        return Err(at_function(
            anyhow!(
                "Argument clauses are not supported on SQLPage function {}",
                function.name
            ),
            function,
            clause,
        ));
    }
    let function = SqlPageFunctionName::from_str(&name.value)
        .map_err(|error| SqlLocation::at_span(error, name.span))?;
    Ok(Some(FunctionCall {
        function,
        name_span: name.span,
    }))
}

pub(super) fn sqlpage_function_ident(name: &ObjectName) -> Option<&Ident> {
    let [
        ObjectNamePart::Identifier(namespace),
        ObjectNamePart::Identifier(name),
    ] = name.0.as_slice()
    else {
        return None;
    };
    (namespace.quote_style.is_none()
        && name.quote_style.is_none()
        && namespace
            .value
            .eq_ignore_ascii_case(SQLPAGE_FUNCTION_NAMESPACE))
    .then_some(name)
}

pub(super) fn emulated_function(function: &Function) -> Option<EmulatedFunction> {
    let [ObjectNamePart::Identifier(name)] = function.name.0.as_slice() else {
        return None;
    };
    if !matches!(function.parameters, FunctionArguments::None)
        || function.filter.is_some()
        || function.null_treatment.is_some()
        || function.over.is_some()
        || !function.within_group.is_empty()
    {
        return None;
    }
    match name.value.to_ascii_lowercase().as_str() {
        "concat" => Some(EmulatedFunction::Concat),
        "coalesce" => Some(EmulatedFunction::Coalesce),
        "json_object" | "jsonb_object" | "json_build_object" | "jsonb_build_object" => {
            Some(EmulatedFunction::JsonObject)
        }
        "json_array" | "jsonb_array" | "json_build_array" | "jsonb_build_array" => {
            Some(EmulatedFunction::JsonArray)
        }
        _ => None,
    }
}

pub(super) fn expression_arguments(
    function: &Function,
    json_object_key_value_pairs: bool,
) -> anyhow::Result<Vec<&SqlExpr>> {
    let FunctionArguments::List(arguments) = &function.args else {
        return Err(at_function(
            anyhow!("Unsupported arguments to {}", function.name),
            function,
            &function.args,
        ));
    };
    if arguments.duplicate_treatment.is_some() || !arguments.clauses.is_empty() {
        let error = anyhow!("Unsupported arguments to {}", function.name);
        return Err(match arguments.clauses.first() {
            Some(clause) => at_function(error, function, clause),
            None => SqlLocation::at_span(error, function.name.span()),
        });
    }
    let mut expressions = Vec::with_capacity(arguments.args.len());
    for argument in &arguments.args {
        match argument {
            FunctionArg::Unnamed(FunctionArgExpr::Expr(expression)) => {
                expressions.push(expression);
            }
            FunctionArg::ExprNamed {
                name,
                arg: FunctionArgExpr::Expr(expression),
                operator: FunctionArgOperator::Colon | FunctionArgOperator::Value,
            } if json_object_key_value_pairs => {
                expressions.push(name);
                expressions.push(expression);
            }
            _ => {
                return Err(at_function(
                    anyhow!("Named and wildcard function arguments are not supported"),
                    function,
                    argument,
                ));
            }
        }
    }
    Ok(expressions)
}

fn at_function(error: anyhow::Error, function: &Function, detail: &impl Spanned) -> anyhow::Error {
    let error = SqlLocation::at_span(error, detail.span());
    SqlLocation::at_span(error, function.name.span())
}

pub(super) fn variable_from_expr(expression: &SqlExpr) -> Option<VariableRef> {
    match expression {
        SqlExpr::Value(ValueWithSpan {
            value: Value::Placeholder(name),
            ..
        }) => Some(variable_from_placeholder(name.clone())),
        SqlExpr::Identifier(identifier) => variable_from_ident(identifier),
        _ => None,
    }
}

fn variable_from_ident(identifier: &Ident) -> Option<VariableRef> {
    if identifier.quote_style.is_some() {
        return None;
    }
    let prefix = identifier.value.chars().next()?;
    matches!(prefix, '$' | ':' | '?').then(|| VariableRef {
        name: identifier.value[prefix.len_utf8()..].to_owned(),
        source: variable_source(prefix),
    })
}

fn variable_from_placeholder(mut name: String) -> VariableRef {
    let source = variable_source(name.remove(0));
    VariableRef { name, source }
}

fn variable_source(prefix: char) -> VariableSource {
    match prefix {
        '$' => VariableSource::SetOrUrl,
        ':' => VariableSource::SetOrForm,
        _ => VariableSource::Url,
    }
}
