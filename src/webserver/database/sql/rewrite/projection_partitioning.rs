//! Assigns selected expressions to the database or per-row `SQLPage` evaluation.

use sqlparser::ast::{
    BinaryOperator, DataType, Expr as SqlExpr, Ident, ObjectNamePart, SelectItem, SetExpr,
    Statement as SqlStatement,
};

use super::sqlpage_expression::{
    EmulatedFunction, SqlPageExpressionContext, build_emulated, build_sqlpage_expr,
    emulated_function, expression_arguments, recognize_sqlpage_function,
};
use crate::webserver::database::sqlpage_expr::{RowExpr, RowInputId, SqlPageExpr};
use crate::webserver::database::{DbInfo, SupportedDatabase};

pub(super) const PRIVATE_ROW_INPUT_PREFIX: &str = "__sqlpage_input_";

/// Ownership assigned to one selected expression before database lowering.
#[allow(clippy::large_enum_variant)]
pub(super) enum PartitionedProjection {
    /// The database evaluates this expression as part of its `SELECT`.
    Database(SqlExpr),
    /// `SQLPage` evaluates this expression for every row returned by the database.
    PerRow(RowExpr),
}

/// Partitions selected expressions and records their private database row inputs.
pub(super) struct ProjectionPartitioner<'a> {
    database: &'a DbInfo,
    pub(super) row_input_json: Vec<bool>,
    pub(super) private_projection: Vec<SelectItem>,
}

struct PerRowContext<'a> {
    row_input_json: &'a mut Vec<bool>,
    private_projection: &'a mut Vec<SelectItem>,
}

impl SqlPageExpressionContext for PerRowContext<'_> {
    type Input = RowInputId;

    fn use_database_expr(&mut self, expression: SqlExpr) -> anyhow::Result<RowExpr> {
        let index = self.row_input_json.len();
        let decode_as_json = is_json_expression(&expression);
        self.private_projection.push(SelectItem::ExprWithAlias {
            expr: expression,
            alias: Ident::with_quote('"', format!("{PRIVATE_ROW_INPUT_PREFIX}{index}")),
        });
        self.row_input_json.push(decode_as_json);
        Ok(SqlPageExpr::Input(RowInputId::new(index)))
    }
}

impl<'a> ProjectionPartitioner<'a> {
    pub(super) fn new(database: &'a DbInfo) -> Self {
        Self {
            database,
            row_input_json: Vec::new(),
            private_projection: Vec::new(),
        }
    }

    /// Splits a projection at SQLPage-supported operations while leaving opaque
    /// database operations in the SQL AST.
    pub(super) fn partition_projection(
        &mut self,
        expression: SqlExpr,
    ) -> anyhow::Result<PartitionedProjection> {
        if !projection_is_per_row(&expression)? {
            return Ok(PartitionedProjection::Database(expression));
        }
        match expression {
            SqlExpr::Function(function) => {
                if recognize_sqlpage_function(&function)?.is_some() {
                    return self
                        .build_row_expr(SqlExpr::Function(function))
                        .map(PartitionedProjection::PerRow);
                }
                let kind = emulated_function(&function)
                    .expect("per-row function ownership was already classified");
                let arguments =
                    expression_arguments(&function, matches!(kind, EmulatedFunction::JsonObject))?
                        .into_iter()
                        .cloned()
                        .map(|argument| {
                            let projection = self.partition_projection(argument)?;
                            self.projection_into_row_expr(projection)
                        })
                        .collect::<anyhow::Result<Vec<_>>>()?;
                Ok(PartitionedProjection::PerRow(build_emulated(
                    kind,
                    arguments,
                    self.database.database_type,
                )?))
            }
            SqlExpr::BinaryOp {
                left,
                op: BinaryOperator::StringConcat,
                right,
            } => {
                let left = self.partition_projection(*left)?;
                let left = self.projection_into_row_expr(left)?;
                let right = self.partition_projection(*right)?;
                let right = self.projection_into_row_expr(right)?;
                Ok(PartitionedProjection::PerRow(SqlPageExpr::Concat {
                    arguments: vec![left, right].into_boxed_slice(),
                    null_behavior: self.database.database_type.concat_operator_null_behavior(),
                }))
            }
            SqlExpr::Nested(expression) => match self.partition_projection(*expression)? {
                PartitionedProjection::Database(expression) => Ok(PartitionedProjection::Database(
                    SqlExpr::Nested(Box::new(expression)),
                )),
                PartitionedProjection::PerRow(expression) => {
                    Ok(PartitionedProjection::PerRow(expression))
                }
            },
            _ => unreachable!("per-row expression ownership was already classified"),
        }
    }

    fn projection_into_row_expr(
        &mut self,
        projection: PartitionedProjection,
    ) -> anyhow::Result<RowExpr> {
        match projection {
            PartitionedProjection::Database(expression) => self.build_row_expr(expression),
            PartitionedProjection::PerRow(expression) => Ok(expression),
        }
    }

    fn build_row_expr(&mut self, expression: SqlExpr) -> anyhow::Result<RowExpr> {
        build_sqlpage_expr(
            self.database,
            &mut PerRowContext {
                row_input_json: &mut self.row_input_json,
                private_projection: &mut self.private_projection,
            },
            expression,
        )
    }
}

/// Determines ownership before mutation so promoted row inputs retain source order.
fn projection_is_per_row(expression: &SqlExpr) -> anyhow::Result<bool> {
    match expression {
        SqlExpr::Function(function) => {
            if recognize_sqlpage_function(function)?.is_some() {
                return Ok(true);
            }
            let Some(kind) = emulated_function(function) else {
                return Ok(false);
            };
            let arguments =
                expression_arguments(function, matches!(kind, EmulatedFunction::JsonObject))?;
            for expression in arguments {
                if projection_is_per_row(expression)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        SqlExpr::BinaryOp {
            left,
            op: BinaryOperator::StringConcat,
            right,
        } => Ok(projection_is_per_row(left)? || projection_is_per_row(right)?),
        SqlExpr::Nested(expression) => projection_is_per_row(expression),
        _ => Ok(false),
    }
}

pub(super) fn detect_public_json_columns(
    statement: &SqlStatement,
    database: SupportedDatabase,
) -> Box<[String]> {
    if matches!(
        database,
        SupportedDatabase::Postgres | SupportedDatabase::Mssql
    ) {
        return Box::new([]);
    }
    let SqlStatement::Query(query) = statement else {
        return Box::new([]);
    };
    let SetExpr::Select(select) = query.body.as_ref() else {
        return Box::new([]);
    };
    select
        .projection
        .iter()
        .filter_map(|item| match item {
            SelectItem::ExprWithAlias { expr, alias } if is_json_expression(expr) => {
                (!alias.value.starts_with(PRIVATE_ROW_INPUT_PREFIX)).then(|| alias.value.clone())
            }
            _ => None,
        })
        .collect()
}

fn is_json_expression(expression: &SqlExpr) -> bool {
    match expression {
        SqlExpr::Function(function) => {
            let [ObjectNamePart::Identifier(name)] = function.name.0.as_slice() else {
                return false;
            };
            matches!(
                name.value.to_ascii_lowercase().as_str(),
                "json_object"
                    | "json_array"
                    | "json_build_object"
                    | "json_build_array"
                    | "to_json"
                    | "to_jsonb"
                    | "json_agg"
                    | "jsonb_agg"
                    | "json_arrayagg"
                    | "json_objectagg"
                    | "json_group_array"
                    | "json_group_object"
                    | "json"
                    | "jsonb"
            )
        }
        SqlExpr::Cast { data_type, .. } => matches!(data_type, DataType::JSON | DataType::JSONB),
        SqlExpr::Nested(inner) => is_json_expression(inner),
        SqlExpr::Case {
            conditions,
            else_result,
            ..
        } => {
            // `CASE WHEN ... THEN json_object(...) ELSE NULL END` yields JSON text or NULL.
            let results = conditions
                .iter()
                .map(|when| &when.result)
                .chain(else_result.as_deref());
            let mut has_json = false;
            for result in results {
                if is_json_expression(result) {
                    has_json = true;
                } else if !is_null_literal(result) {
                    return false;
                }
            }
            has_json
        }
        _ => false,
    }
}

fn is_null_literal(expression: &SqlExpr) -> bool {
    match expression {
        SqlExpr::Value(value) => matches!(value.value, sqlparser::ast::Value::Null),
        SqlExpr::Nested(inner) => is_null_literal(inner),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlparser::dialect::SQLiteDialect;
    use sqlparser::parser::Parser;

    fn json_columns(sql: &str) -> Vec<String> {
        let statement = Parser::parse_sql(&SQLiteDialect {}, sql).unwrap().remove(0);
        detect_public_json_columns(&statement, SupportedDatabase::Sqlite).into_vec()
    }

    #[test]
    fn json_object_inside_case_is_a_json_column() {
        let cols = json_columns(
            "SELECT CASE WHEN a != '' THEN json_object('icon', 'clock') ELSE NULL END AS item, \
             (CASE WHEN a != '' THEN json_array(1) END) AS other, \
             CASE WHEN a THEN 'text' ELSE NULL END AS plain, \
             CASE WHEN a THEN json_object('x', 1) ELSE 'text' END AS mixed \
             FROM t",
        );
        assert_eq!(cols, ["item", "other"]);
    }
}
