//! Rejects database clauses that depend on columns computed later by `SQLPage`.

use std::ops::ControlFlow;

use anyhow::anyhow;
use sqlparser::ast::{
    Expr as SqlExpr, GroupByExpr, OrderByKind, Query, Select, SelectItem, SetExpr, Value,
    ValueWithSpan, Visit, Visitor,
};
use sqlparser::tokenizer::Span;

use super::super::statement::OutputColumn;
use super::sqlpage_expression::sqlpage_function_ident;
use crate::webserver::database::diagnostic::SqlLocation;
use crate::webserver::database::sqlpage_expr::RowExpr;

pub(super) fn reject_distinct_sqlpage_projection(select: &Select) -> anyhow::Result<()> {
    if select.distinct.is_some()
        && let Some(span) = select.projection.iter().find_map(sqlpage_function_span)
    {
        return Err(SqlLocation::at_span(
            anyhow!(
                "SQLPage-computed projections cannot be used with SELECT DISTINCT because DISTINCT must be evaluated by the database"
            ),
            span,
        ));
    }
    Ok(())
}

pub(super) fn reject_references(
    query: &Query,
    computed_columns: &[OutputColumn<RowExpr>],
) -> anyhow::Result<()> {
    let SetExpr::Select(select) = query.body.as_ref() else {
        return Ok(());
    };
    let validator = ComputedColumnValidator(computed_columns);
    validator.reject("WHERE", select.selection.iter(), false)?;
    if let GroupByExpr::Expressions(expressions, _) = &select.group_by {
        validator.reject("GROUP BY", expressions, true)?;
    }
    for (clause, expression) in [
        ("HAVING", select.having.as_ref()),
        ("QUALIFY", select.qualify.as_ref()),
    ] {
        validator.reject(clause, expression, false)?;
    }
    for (clause, expressions) in [
        ("CLUSTER BY", select.cluster_by.as_slice()),
        ("DISTRIBUTE BY", select.distribute_by.as_slice()),
    ] {
        validator.reject(clause, expressions, false)?;
    }
    validator.reject(
        "SORT BY",
        select.sort_by.iter().map(|ordering| &ordering.expr),
        true,
    )?;
    if let Some(order_by) = &query.order_by
        && let OrderByKind::Expressions(expressions) = &order_by.kind
    {
        validator.reject(
            "ORDER BY",
            expressions.iter().map(|ordering| &ordering.expr),
            true,
        )?;
    }
    Ok(())
}

struct ComputedColumnValidator<'a>(&'a [OutputColumn<RowExpr>]);

impl ComputedColumnValidator<'_> {
    fn reject<'a>(
        &self,
        clause: &str,
        expressions: impl IntoIterator<Item = &'a SqlExpr>,
        reject_ordinal: bool,
    ) -> anyhow::Result<()> {
        if self.0.is_empty() {
            return Ok(());
        }
        let find_reference = |expression: &SqlExpr| {
            if reject_ordinal
                && let SqlExpr::Value(ValueWithSpan {
                    value: Value::Number(_, _),
                    span,
                }) = expression
            {
                return Some(*span);
            }
            expression
                .visit(&mut ComputedAliasFinder(self.0))
                .break_value()
        };
        if let Some(span) = expressions.into_iter().find_map(find_reference) {
            let reason = match clause {
                "GROUP BY" => "grouping is performed by the database",
                "SORT BY" | "ORDER BY" => "ordering is performed by the database",
                _ => "it is evaluated by the database",
            };
            return Err(SqlLocation::at_span(
                anyhow!("{clause} cannot reference a SQLPage-computed column because {reason}"),
                span,
            ));
        }
        Ok(())
    }
}

struct ComputedAliasFinder<'a>(&'a [OutputColumn<RowExpr>]);

impl Visitor for ComputedAliasFinder<'_> {
    type Break = Span;

    fn pre_visit_expr(&mut self, expression: &SqlExpr) -> ControlFlow<Self::Break> {
        if let SqlExpr::Identifier(identifier) = expression
            && self
                .0
                .iter()
                .any(|column| identifier.value.eq_ignore_ascii_case(&column.name))
        {
            return ControlFlow::Break(identifier.span);
        }
        ControlFlow::Continue(())
    }
}

fn sqlpage_function_span(item: &SelectItem) -> Option<Span> {
    struct SqlPageFunctionFinder;
    impl Visitor for SqlPageFunctionFinder {
        type Break = Span;

        fn pre_visit_expr(&mut self, expression: &SqlExpr) -> ControlFlow<Self::Break> {
            if let SqlExpr::Function(function) = expression
                && let Some(name) = sqlpage_function_ident(&function.name)
            {
                return ControlFlow::Break(name.span);
            }
            ControlFlow::Continue(())
        }
    }
    item.visit(&mut SqlPageFunctionFinder).break_value()
}
