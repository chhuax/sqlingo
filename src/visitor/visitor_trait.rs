//! Visitor trait for AST traversal
//!
//! Based on Druid's Visitor pattern

use crate::ast::*;

pub trait Visitor {
    type Output;

    fn visit_statement(&mut self, stmt: &Statement) -> Self::Output {
        match stmt {
            Statement::Select(s) => self.visit_select(s),
            Statement::Insert(i) => self.visit_insert(i),
        }
    }

    fn visit_select(&mut self, stmt: &SelectStatement) -> Self::Output;
    fn visit_insert(&mut self, stmt: &InsertStatement) -> Self::Output;
    fn visit_expr(&mut self, expr: &Expr) -> Self::Output;
}
