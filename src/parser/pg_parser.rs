//! PostgreSQL 语法解析器
//!
//! 基于 Druid 设计的递归下降解析器
//! 
//! # 解析策略
//! - 递归下降：每个语法规则对应一个解析方法
//! - 优先级爬升：处理表达式的运算符优先级
//! - 前瞻一个 Token：通过查看当前 Token 决定解析路径
//! 
//! # 语法规则示例
//! ```text
//! SELECT语句 ::= SELECT [DISTINCT] 列列表
//!               [FROM 表引用]
//!               [WHERE 条件表达式]
//!               [GROUP BY 表达式列表]
//!               [HAVING 条件表达式]
//!               [ORDER BY 排序列表]
//!               [LIMIT 数字]
//!               [OFFSET 数字]
//! 
//! 表达式 ::= OR表达式
//! OR表达式 ::= AND表达式 { OR AND表达式 }
//! AND表达式 ::= 比较表达式 { AND 比较表达式 }
//! 比较表达式 ::= 加法表达式 [ 比较运算符 加法表达式 ]
//! ...
//! ```

use crate::ast::*;
use crate::error::{ParseError, Result};
use crate::lexer::{PgLexer, Token};

/// PostgreSQL 语法解析器
/// 
/// # 字段说明
/// - `lexer`: 词法分析器，提供 Token 流
/// - `current`: 当前 Token（前瞻）
/// - `token_start`: 当前 Token 的起始位置（用于提取文本）
/// 
/// # 使用示例
/// ```rust
/// let mut parser = PgParser::new("SELECT * FROM users")?;
/// let stmt = parser.parse()?;
/// match stmt {
///     Statement::Select(select) => {
///         println!("解析到 SELECT 语句");
///     }
///     _ => {}
/// }
/// ```
pub struct PgParser<'a> {
    lexer: PgLexer<'a>,     // 词法分析器
    current: Token,          // 当前 Token（前瞻）
    token_start: usize,      // Token 起始位置
}

impl<'a> PgParser<'a> {
    pub fn new(input: &'a str) -> Result<Self> {
        let mut lexer = PgLexer::new(input);
        let current = lexer.next_token()?;
        Ok(Self {
            lexer,
            current,
            token_start: 0,
        })
    }

    /// Parse a SQL statement
    pub fn parse(&mut self) -> Result<Statement> {
        match self.current {
            Token::Select => self.parse_select(),
            Token::Insert => self.parse_insert(),
            _ => Err(ParseError::Custom(format!(
                "Expected SELECT or INSERT, found {}",
                self.current
            ))),
        }
    }

    /// Parse SELECT statement
    fn parse_select(&mut self) -> Result<Statement> {
        self.expect(Token::Select)?;

        let mut stmt = SelectStatement::new();

        // DISTINCT
        if self.current == Token::Distinct {
            stmt.distinct = true;
            self.advance()?;
        }

        // SELECT list
        stmt.columns = self.parse_select_list()?;

        // FROM clause
        if self.current == Token::From {
            self.advance()?;
            stmt.from = Some(self.parse_table_ref()?);
        }

        // WHERE clause
        if self.current == Token::Where {
            self.advance()?;
            stmt.where_clause = Some(self.parse_expr()?);
        }

        // GROUP BY clause
        if self.current == Token::Group {
            self.advance()?;
            self.expect(Token::By)?;
            stmt.group_by = self.parse_expr_list()?;
        }

        // HAVING clause
        if self.current == Token::Having {
            self.advance()?;
            stmt.having = Some(self.parse_expr()?);
        }

        // ORDER BY clause
        if self.current == Token::Order {
            self.advance()?;
            self.expect(Token::By)?;
            stmt.order_by = self.parse_order_by_list()?;
        }

        // LIMIT clause
        if self.current == Token::Limit {
            self.advance()?;
            stmt.limit = Some(self.parse_primary_expr()?);
        }

        // OFFSET clause
        if self.current == Token::Offset {
            self.advance()?;
            stmt.offset = Some(self.parse_primary_expr()?);
        }

        Ok(Statement::Select(stmt))
    }

    /// Parse INSERT statement (simplified)
    fn parse_insert(&mut self) -> Result<Statement> {
        self.expect(Token::Insert)?;
        // TODO: Implement INSERT parsing
        Err(ParseError::Custom(
            "INSERT statement not yet implemented".to_string(),
        ))
    }

    /// Parse SELECT column list
    fn parse_select_list(&mut self) -> Result<Vec<Expr>> {
        let mut columns = Vec::new();

        loop {
            columns.push(self.parse_expr()?);

            if self.current == Token::Comma {
                self.advance()?;
            } else {
                break;
            }
        }

        Ok(columns)
    }

    /// Parse table reference
    fn parse_table_ref(&mut self) -> Result<TableRef> {
        let name = self.parse_identifier()?;

        let alias = if self.current == Token::As {
            self.advance()?;
            Some(self.parse_identifier()?)
        } else if self.current == Token::Identifier {
            Some(self.parse_identifier()?)
        } else {
            None
        };

        Ok(TableRef { name, alias })
    }

    /// Parse expression list
    fn parse_expr_list(&mut self) -> Result<Vec<Expr>> {
        let mut exprs = Vec::new();

        loop {
            exprs.push(self.parse_expr()?);

            if self.current == Token::Comma {
                self.advance()?;
            } else {
                break;
            }
        }

        Ok(exprs)
    }

    /// Parse ORDER BY list
    fn parse_order_by_list(&mut self) -> Result<Vec<OrderByExpr>> {
        let mut list = Vec::new();

        loop {
            let expr = self.parse_expr()?;
            let asc = true; // TODO: handle ASC/DESC

            list.push(OrderByExpr { expr, asc });

            if self.current == Token::Comma {
                self.advance()?;
            } else {
                break;
            }
        }

        Ok(list)
    }

    /// Parse expression (with precedence)
    fn parse_expr(&mut self) -> Result<Expr> {
        self.parse_or_expr()
    }

    /// Parse OR expression
    fn parse_or_expr(&mut self) -> Result<Expr> {
        let mut left = self.parse_and_expr()?;

        while self.current == Token::Or {
            self.advance()?;
            let right = self.parse_and_expr()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: BinaryOperator::Or,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    /// Parse AND expression
    fn parse_and_expr(&mut self) -> Result<Expr> {
        let mut left = self.parse_comparison_expr()?;

        while self.current == Token::And {
            self.advance()?;
            let right = self.parse_comparison_expr()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: BinaryOperator::And,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    /// Parse comparison expression
    fn parse_comparison_expr(&mut self) -> Result<Expr> {
        let mut left = self.parse_additive_expr()?;

        let op = match self.current {
            Token::Eq => BinaryOperator::Eq,
            Token::Ne => BinaryOperator::Ne,
            Token::Lt => BinaryOperator::Lt,
            Token::Gt => BinaryOperator::Gt,
            Token::Le => BinaryOperator::Le,
            Token::Ge => BinaryOperator::Ge,
            Token::Like => BinaryOperator::Like,
            Token::In => BinaryOperator::In,
            _ => return Ok(left),
        };

        self.advance()?;
        let right = self.parse_additive_expr()?;

        Ok(Expr::BinaryOp {
            left: Box::new(left),
            op,
            right: Box::new(right),
        })
    }

    /// Parse additive expression (+ -)
    fn parse_additive_expr(&mut self) -> Result<Expr> {
        let mut left = self.parse_multiplicative_expr()?;

        loop {
            let op = match self.current {
                Token::Plus => BinaryOperator::Plus,
                Token::Minus => BinaryOperator::Minus,
                Token::Concat => BinaryOperator::Concat,
                _ => break,
            };

            self.advance()?;
            let right = self.parse_multiplicative_expr()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    /// Parse multiplicative expression (* / %)
    fn parse_multiplicative_expr(&mut self) -> Result<Expr> {
        let mut left = self.parse_unary_expr()?;

        loop {
            let op = match self.current {
                Token::Star => BinaryOperator::Multiply,
                Token::Slash => BinaryOperator::Divide,
                Token::Percent => BinaryOperator::Modulo,
                _ => break,
            };

            self.advance()?;
            let right = self.parse_unary_expr()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    /// Parse unary expression
    fn parse_unary_expr(&mut self) -> Result<Expr> {
        match self.current {
            Token::Not => {
                self.advance()?;
                let expr = self.parse_unary_expr()?;
                Ok(Expr::UnaryOp {
                    op: UnaryOperator::Not,
                    expr: Box::new(expr),
                })
            }
            Token::Minus => {
                self.advance()?;
                let expr = self.parse_unary_expr()?;
                Ok(Expr::UnaryOp {
                    op: UnaryOperator::Minus,
                    expr: Box::new(expr),
                })
            }
            _ => self.parse_primary_expr(),
        }
    }

    /// Parse primary expression
    fn parse_primary_expr(&mut self) -> Result<Expr> {
        match self.current {
            Token::Number => {
                let text = self.current_token_text();
                self.advance()?;
                Ok(Expr::Number(text))
            }
            Token::String => {
                let text = self.current_token_text();
                self.advance()?;
                Ok(Expr::String(text))
            }
            Token::Null => {
                self.advance()?;
                Ok(Expr::Null)
            }
            Token::Star => {
                self.advance()?;
                Ok(Expr::Wildcard)
            }
            Token::Identifier => {
                let name = self.parse_identifier()?;

                // Check for function call
                if self.current == Token::LParen {
                    self.advance()?;
                    let args = if self.current != Token::RParen {
                        self.parse_expr_list()?
                    } else {
                        Vec::new()
                    };
                    self.expect(Token::RParen)?;
                    Ok(Expr::FunctionCall { name, args })
                }
                // Check for qualified name
                else if self.current == Token::Dot {
                    self.advance()?;
                    let column = self.parse_identifier()?;
                    Ok(Expr::QualifiedName {
                        qualifier: name,
                        name: column,
                    })
                } else {
                    Ok(Expr::Identifier(name))
                }
            }
            Token::LParen => {
                self.advance()?;
                let expr = self.parse_expr()?;
                self.expect(Token::RParen)?;
                Ok(expr)
            }
            _ => Err(ParseError::Custom(format!(
                "Unexpected token in expression: {}",
                self.current
            ))),
        }
    }

    /// Parse identifier
    fn parse_identifier(&mut self) -> Result<String> {
        if self.current != Token::Identifier {
            return Err(ParseError::Custom(format!(
                "Expected identifier, found {}",
                self.current
            )));
        }
        let text = self.current_token_text();
        self.advance()?;
        Ok(text)
    }

    /// Get current token text
    fn current_token_text(&self) -> String {
        self.lexer.token_text(self.token_start).to_string()
    }

    /// Expect a specific token
    fn expect(&mut self, expected: Token) -> Result<()> {
        if self.current == expected {
            self.advance()
        } else {
            Err(ParseError::UnexpectedToken {
                expected: format!("{}", expected),
                found: format!("{}", self.current),
                pos: self.lexer.position(),
            })
        }
    }

    /// Advance to next token
    fn advance(&mut self) -> Result<()> {
        self.token_start = self.lexer.position();
        self.current = self.lexer.next_token()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_select() {
        let sql = "SELECT id, name FROM users";
        let mut parser = PgParser::new(sql).unwrap();
        let stmt = parser.parse().unwrap();

        if let Statement::Select(select) = stmt {
            assert_eq!(select.columns.len(), 2);
            assert!(select.from.is_some());
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_parse_select_with_where() {
        let sql = "SELECT * FROM users WHERE id > 100";
        let mut parser = PgParser::new(sql).unwrap();
        let stmt = parser.parse().unwrap();

        if let Statement::Select(select) = stmt {
            assert!(select.where_clause.is_some());
        } else {
            panic!("Expected SELECT statement");
        }
    }
}
