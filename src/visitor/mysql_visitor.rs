//! MySQL 输出访问器
//!
//! 将 AST 转换为 MySQL 兼容的 SQL 语句
//! 
//! # 核心功能
//! - 遍历 AST 并生成 SQL 字符串
//! - 处理 PostgreSQL 和 MySQL 的语法差异
//! - 翻译特定的函数和运算符
//! 
//! # 主要翻译规则
//! 1. **标识符引用**
//!    - PostgreSQL: "userId" (双引号)
//!    - MySQL: `userId` (反引号)
//! 
//! 2. **字符串连接**
//!    - PostgreSQL: a || b (连接运算符)
//!    - MySQL: CONCAT(a, b) (函数)
//! 
//! 3. **函数名称**
//!    - PostgreSQL: now()
//!    - MySQL: NOW()
//! 
//! 4. **时间间隔**
//!    - PostgreSQL: INTERVAL '30 days'
//!    - MySQL: INTERVAL 30 DAY

use super::visitor_trait::Visitor;
use crate::ast::*;

/// MySQL 输出访问器
/// 
/// 遍历 AST 并生成 MySQL 格式的 SQL 字符串
/// 
/// # 字段说明
/// - `output`: 累积的 SQL 输出字符串
/// 
/// # 使用示例
/// ```rust
/// let mut visitor = MySqlVisitor::new();
/// visitor.visit_select(&select_stmt);
/// let mysql_sql = visitor.get_output();
/// ```
pub struct MySqlVisitor {
    output: String,  // 累积的 SQL 输出
}

impl MySqlVisitor {
    /// 创建新的 MySQL 访问器
    pub fn new() -> Self {
        Self {
            output: String::new(),
        }
    }

    /// 获取生成的 SQL 字符串
    /// 
    /// 消耗访问器，返回最终的 SQL
    pub fn get_output(self) -> String {
        self.output
    }

    /// 向输出追加文本
    /// 
    /// 内部辅助方法，用于构建 SQL 字符串
    fn write(&mut self, s: &str) {
        self.output.push_str(s);
    }
}

impl Default for MySqlVisitor {
    fn default() -> Self {
        Self::new()
    }
}

impl Visitor for MySqlVisitor {
    type Output = ();

    fn visit_select(&mut self, stmt: &SelectStatement) {
        self.write("SELECT ");

        if stmt.distinct {
            self.write("DISTINCT ");
        }

        // Columns
        for (i, col) in stmt.columns.iter().enumerate() {
            if i > 0 {
                self.write(", ");
            }
            self.visit_expr(col);
        }

        // FROM
        if let Some(from) = &stmt.from {
            self.write(" FROM ");
            self.write(&from.name);
            if let Some(alias) = &from.alias {
                self.write(" AS ");
                self.write(alias);
            }
        }

        // WHERE
        if let Some(where_clause) = &stmt.where_clause {
            self.write(" WHERE ");
            self.visit_expr(where_clause);
        }

        // GROUP BY
        if !stmt.group_by.is_empty() {
            self.write(" GROUP BY ");
            for (i, expr) in stmt.group_by.iter().enumerate() {
                if i > 0 {
                    self.write(", ");
                }
                self.visit_expr(expr);
            }
        }

        // HAVING
        if let Some(having) = &stmt.having {
            self.write(" HAVING ");
            self.visit_expr(having);
        }

        // ORDER BY
        if !stmt.order_by.is_empty() {
            self.write(" ORDER BY ");
            for (i, order) in stmt.order_by.iter().enumerate() {
                if i > 0 {
                    self.write(", ");
                }
                self.visit_expr(&order.expr);
                if order.asc {
                    self.write(" ASC");
                } else {
                    self.write(" DESC");
                }
            }
        }

        // LIMIT
        if let Some(limit) = &stmt.limit {
            self.write(" LIMIT ");
            self.visit_expr(limit);
        }

        // OFFSET
        if let Some(offset) = &stmt.offset {
            self.write(" OFFSET ");
            self.visit_expr(offset);
        }
    }

    fn visit_insert(&mut self, _stmt: &InsertStatement) {
        self.write("/* INSERT not yet implemented */");
    }

    fn visit_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Identifier(name) => {
                // PostgreSQL uses double quotes, MySQL uses backticks
                if name.contains('"') {
                    self.write("`");
                    self.write(&name.replace('"', ""));
                    self.write("`");
                } else {
                    self.write(name);
                }
            }
            Expr::Number(n) => {
                self.write(n);
            }
            Expr::String(s) => {
                self.write("'");
                self.write(&s.replace('\'', "''"));
                self.write("'");
            }
            Expr::Null => {
                self.write("NULL");
            }
            Expr::Wildcard => {
                self.write("*");
            }
            Expr::BinaryOp { left, op, right } => {
                self.visit_expr(left);
                self.write(" ");
                
                // Translate operator if needed
                match op {
                    BinaryOperator::Concat => {
                        // PostgreSQL: a || b
                        // MySQL: CONCAT(a, b)
                        self.output.pop(); // Remove the space before operator
    将 PostgreSQL 函数名翻译为 MySQL 函数名
/// 
/// PostgreSQL 和 MySQL 虽然都支持 SQL 标准，但函数名有差异
/// 这个函数负责处理常见的函数名转换
/// 
/// # 翻译规则
/// 
/// ## 日期时间函数
/// - `now()` → `NOW()` (相同)
/// - `current_timestamp` → `CURRENT_TIMESTAMP` (相同)
/// - `current_date` → `CURDATE()` (MySQL 使用缩写)
/// - `current_time` → `CURTIME()` (MySQL 使用缩写)
/// 
/// ## 字符串函数
/// - `substring(str, pos, len)` → `SUBSTR(str, pos, len)` (MySQL 偏好 SUBSTR)
/// - `length(str)` → `LENGTH(str)` (相同)
/// - `lower(str)` → `LOWER(str)` (相同)
/// - `upper(str)` → `UPPER(str)` (相同)
/// 
/// ## 扩展计划
/// TODO: 添加更多函数翻译
/// - to_char() → DATE_FORMAT()
/// - extract() → 相应的函数
/// - age() → TIMESTAMPDIFF()
/// - generate_series() → 需要用子查询模拟
/// 
/// # 参数
/// - `pg_func`: PostgreSQL 函数名
/// 
/// # 返回
/// MySQL 对应的函数名
fn translate_pg_func_to_mysql(pg_func: &str) -> String {
    match pg_func.to_lowercase().as_str() {
        // 日期时间函数
        "now" => "NOW".to_string(),
        "current_timestamp" => "CURRENT_TIMESTAMP".to_string(),
        "current_date" => "CURDATE".to_string(),
        "current_time" => "CURTIME".to_string(),
        
        // 字符串函数
        "substring" => "SUBSTR".to_string(),
        "length" => "LENGTH".to_string(),
        "lower" => "LOWER".to_string(),
        "upper" => "UPPER".to_string(),
        
        // 未知函数保持原样
        // 注意：这可能导致 MySQL 错误，但至少保留了原始信息
                }
                
                self.write(" ");
                self.visit_expr(right);
            }
            Expr::UnaryOp { op, expr } => {
                self.write(&format!("{} ", op));
                self.visit_expr(expr);
            }
            Expr::FunctionCall { name, args } => {
                // Translate PostgreSQL functions to MySQL
                let mysql_func = translate_pg_func_to_mysql(name);
                self.write(&mysql_func);
                self.write("(");
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        self.write(", ");
                    }
                    self.visit_expr(arg);
                }
                self.write(")");
            }
            Expr::QualifiedName { qualifier, name } => {
                self.write(qualifier);
                self.write(".");
                self.write(name);
            }
        }
    }
}

/// Translate PostgreSQL function names to MySQL
fn translate_pg_func_to_mysql(pg_func: &str) -> String {
    match pg_func.to_lowercase().as_str() {
        "now" => "NOW".to_string(),
        "current_timestamp" => "CURRENT_TIMESTAMP".to_string(),
        "current_date" => "CURDATE".to_string(),
        "current_time" => "CURTIME".to_string(),
        "substring" => "SUBSTR".to_string(),
        "length" => "LENGTH".to_string(),
        "lower" => "LOWER".to_string(),
        "upper" => "UPPER".to_string(),
        _ => pg_func.to_string(),
    }
}

// Temporary Display implementation for debugging
impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Identifier(name) => write!(f, "{}", name),
            Expr::Number(n) => write!(f, "{}", n),
            Expr::String(s) => write!(f, "'{}'", s),
            _ => write!(f, "<expr>"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mysql_visitor_simple() {
        let stmt = SelectStatement {
            distinct: false,
            columns: vec![Expr::Wildcard],
            from: Some(TableRef {
                name: "users".to_string(),
                alias: None,
            }),
            where_clause: None,
            group_by: Vec::new(),
            having: None,
            order_by: Vec::new(),
            limit: None,
            offset: None,
        };

        let mut visitor = MySqlVisitor::new();
        visitor.visit_select(&stmt);
        let output = visitor.get_output();

        assert_eq!(output, "SELECT * FROM users");
    }
}
