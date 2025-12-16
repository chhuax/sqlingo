//! PostgreSQL 词法分析器
//!
//! 基于阿里巴巴 Druid 的手写词法分析器设计，追求极致性能
//! 
//! # 设计原则
//! - 零拷贝：使用字符串切片而不是分配新字符串
//! - 单次遍历：一次扫描完成词法分析
//! - 内联优化：关键路径函数全部内联
//! - 哈希匹配：使用 FNV 哈希快速识别关键字

use super::char_types::*;
use super::token::Token;
use crate::error::{ParseError, Result};

/// PostgreSQL 词法分析器
/// 
/// # 生命周期参数
/// - `'a`: 输入字符串的生命周期，确保词法分析器不会超过输入字符串的生命周期
/// 
/// # 字段说明
/// - `input`: 原始 SQL 输入字符串（零拷贝引用）
/// - `pos`: 当前扫描位置（字节偏移）
/// - `current`: 当前字符（Option 类型，EOF 时为 None）
/// 
/// # 使用示例
/// ```rust
/// let mut lexer = PgLexer::new("SELECT * FROM users");
/// while let Ok(token) = lexer.next_token() {
///     if token == Token::Eof {
///         break;
///     }
///     println!("{:?}", token);
/// }
/// ```
pub struct PgLexer<'a> {
    input: &'a str,           // 输入 SQL 字符串（零拷贝引用）
    pos: usize,               // 当前扫描位置（字节索引）
    current: Option<char>,    // 当前字符（EOF 时为 None）
}

impl<'a> PgLexer<'a> {
    /// 创建新的词法分析器
    /// 
    /// 跳过空白字符
    /// 
    /// SQL 中的空白字符（空格、制表符、换行等）没有语义意义
    /// 在词法分析时需要跳过
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current {
            if is_whitespace(ch) {
                self.advance();
            } else {
                break;
            }
        }
    }

    /// 跳过单行注释 (-- 注释内容)
    /// 
    /// PostgreSQL 和 MySQL 都支持 `--` 风格的单行注释
    /// 注释从 `--` 开始，到行尾结束
    fn skip_line_comment(&mut self) {
        while let Some(ch) = self.current {
            self.advance();
            if ch == '\n' {
                break;  // 遇到换行符，注释结束
            }
        }
    }

    /// 跳过多行注释 (/* 注释内容 */)
    /// 
    /// 多行注释可以跨越多行，支持嵌套（某些数据库）
    /// 
    /// # 错误
    /// 如果注释未正确结束（缺少 */），返回错误
    fn skip_block_comment(&mut self) -> Result<()> {
        self.advance(); // 跳过 '/'
        self.advance(); // 跳过 '*'

        while let Some(ch) = self.current {
            if ch == '*' {
                self.advance();
                if self.current == Some('/') {
                    self.advance();
                    return Ok(());  // 找到注释结束标记
                }
            } else {
                self.advance();
            }
        }

        // 到达文件末尾仍未找到注释结束
        Err(ParseError::Custom("未结束的块注释
            self.pos += ch.len_utf8();
            self.current = self.peek_char();
        }
    }

    /// Skip whitespace
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current {
            if is_whitespace(ch) {
                self.advance();
            } else {
                break;
            }
        }
    }

    /// Skip single-line comment (-- comment)
    fn skip_line_comment(&mut self) {
        while let Some(ch) = self.current {
            self.advance();
            if ch == '\n' {
                break;
            }
        }
    }

    /// Skip multi-line comment (/* comment */)
    fn skip_block_comment(&mut self) -> Result<()> {
        self.advance(); // skip '/'
        self.advance(); // skip '*'

        while let Some(ch) = self.current {
            if ch == '*' {
                self.advance();
        扫描标识符或关键字
    /// 
    /// 标识符是表名、列名、函数名等的名称
    /// 关键字是 SQL 语言的保留字（SELECT、FROM 等）
    /// 
    /// # 工作流程
    /// 1. 记录起始位置
    /// 2. 扫描所有标识符字符（字母、数字、下划线）
    /// 3. 提取标识符文本（零拷贝切片）
    /// 4. 将文本转为小写后匹配关键字
    /// 5. 如果匹配成功返回关键字 Token，否则返回 Identifier
    /// 
    /// # 性能优化
    /// - 使用字符串切片，避免内存分配
    /// - 小写转换只在需要时进行
    /// - 可以考虑使用 FNV 哈希进一步优化（TODO）
    /// 
    /// # 示例
    /// - "SELECT" -> Token::Select（关键字）
    /// - "user_id" -> Token::Identifier（标识符）
    /// - "MyTable" -> Token::Identifier（标识符）
    fn scan_identifier(&mut self) -> Result<Token> {
        let start = self.pos;

        // 扫描标识符的所有字符
        while let Some(ch) = self.current {
            if is_identifier_char(ch) {
                self.advance();
            } else {
                break;
            }
        }

        // 零拷贝获取标识符文本
        let ident = &self.input[start..self.pos];

        // 使用小写比较快速匹配关键字
        // 基于 Druid 的 FNV 哈希方法
        // TODO: 可以预计算关键字哈希，使用哈希表匹配更快
        Ok(match ident.to_lowercase().as_str() {
            // DML 语句
            "select" => Token::Select,
            "insert" => Token::Insert,
            "update" => Token::Update,
            "delete" => Token::Delete,
            
            // 子句关键字
            "from" => Token::From,
            "where" => Token::Where,
            "join" => Token::Join,
            "left" => Token::Left,
            "right" => Token::Right,
            "inner" => Token::Inner,
            "outer" => Token::Outer,
            "on" => Token::On,
            "as" => Token::As,
            
            // 逻辑运算符
            "and" => Token::And,
            "or" => Token::Or,
            "not" => Token::Not,
            "in" => Token::In,
            "exists" => Token::Exists,
            "between" => Token::Between,
            "like" => Token::Like,
            "is" => Token::Is,
            "null" => Token::Null,
            
            // 聚合和排序
            "group" => Token::Group,
            "having" => Token::Having,
            "order" => Token::Order,
            "by" => Token::By,
            "limit" => Token::Limit,
            "offset" => Token::Offset,
            
            // DDL 语句
            "create" => Token::Create,
            "alter" => Token::Alter,
            "drop" => Token::Drop,
            "table" => Token::Table,
            "index" => Token::Index,
            "view" => Token::View,
            
            // 其他
            "distinct" => Token::Distinct,
            "all" => Token::All,
            
            // 不是关键字，是普通标识符aving,
            "order" => Token::Order,
            "by" => Token::By,
            "limit" => Token::Limit,
            "offset" => Token::Offset,
            "create" => Token::Create,
            "alter" => Token::Alter,
            "drop" => Token::Drop,
            "table" => Token::Table,
            "index" => Token::Index,
            "view" => Token::View,
            "distinct" => Token::Distinct,
            "all" => Token::All,
            _ => Token::Identifier,
        })
    }

    /// Scan number literal
    fn scan_number(&mut self) -> Result<Token> {
        while let Some(ch) = self.current {
            if is_digit(ch) || ch == '.' {
                self.advance();
            } else {
                break;
            }
        }
        Ok(Token::Number)
    }

    /// Scan string literal ('string' or "string")
    fn scan_string(&mut self, quote: char) -> Result<Token> {
        self.advance(); // skip opening quote

        while let Some(ch) = self.current {
            if ch == quote {
                self.advance(); // skip closing quote
                // Handle doubled quotes ('' or "")
                if self.current == Some(quote) {
                    self.advance();
                } else {
                    break;
                }
            } else if ch == '\\' {
                self.advance(); // skip backslash
                if self.current.is_some() {
                    self.advance(); // skip escaped character
                }
            } else {
                self.advance();
            }
        }

        Ok(Token::String)
    }

    /// Get next token
    pub fn next_token(&mut self) -> Result<Token> {
        self.skip_whitespace();

        // Handle comments
        if self.current == Some('-') && self.input[self.pos..].starts_with("--") {
            self.skip_line_comment();
            self.skip_whitespace();
        }

        if self.current == Some('/') && self.input[self.pos..].starts_with("/*") {
            self.skip_block_comment()?;
            self.skip_whitespace();
        }

        match self.current {
            None => Ok(Token::Eof),

            Some(ch) if is_identifier_start(ch) => self.scan_identifier(),

            Some(ch) if is_digit(ch) => self.scan_number(),

            Some('\'') => self.scan_string('\''),
            Some('"') => self.scan_string('"'),

            Some('(') => {
                self.advance();
                Ok(Token::LParen)
            }
            Some(')') => {
                self.advance();
                Ok(Token::RParen)
            }
            Some(',') => {
                self.advance();
                Ok(Token::Comma)
            }
            Some(';') => {
                self.advance();
                Ok(Token::Semicolon)
            }
            Some('.') => {
                self.advance();
                Ok(Token::Dot)
            }
            Some('+') => {
                self.advance();
                Ok(Token::Plus)
            }
            Some('-') => {
                self.advance();
                Ok(Token::Minus)
            }
            Some('*') => {
                self.advance();
                Ok(Token::Star)
            }
            Some('/') => {
                self.advance();
                Ok(Token::Slash)
            }
            Some('%') => {
                self.advance();
                Ok(Token::Percent)
            }
            Some('=') => {
                self.advance();
                Ok(Token::Eq)
            }
            Some('<') => {
                self.advance();
                if self.current == Some('=') {
                    self.advance();
                    Ok(Token::Le)
                } else if self.current == Some('>') {
                    self.advance();
                    Ok(Token::Ne)
                } else {
                    Ok(Token::Lt)
                }
            }
            Some('>') => {
                self.advance();
                if self.current == Some('=') {
                    self.advance();
                    Ok(Token::Ge)
                } else {
                    Ok(Token::Gt)
                }
            }
            Some('!') => {
                self.advance();
                if self.current == Some('=') {
                    self.advance();
                    Ok(Token::Ne)
                } else {
                    Err(ParseError::UnexpectedChar {
                        ch: '!',
                        pos: self.pos - 1,
                    })
                }
            }
            Some('|') => {
                self.advance();
                if self.current == Some('|') {
                    self.advance();
                    Ok(Token::Concat)
                } else {
                    Err(ParseError::UnexpectedChar {
                        ch: '|',
                        pos: self.pos - 1,
                    })
                }
            }

            Some(ch) => Err(ParseError::UnexpectedChar { ch, pos: self.pos }),
        }
    }

    /// Get string value for identifier or string token
    pub fn token_text(&self, start_pos: usize) -> &'a str {
        &self.input[start_pos..self.pos]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keywords() {
        let mut lexer = PgLexer::new("SELECT FROM WHERE");
        assert_eq!(lexer.next_token().unwrap(), Token::Select);
        assert_eq!(lexer.next_token().unwrap(), Token::From);
        assert_eq!(lexer.next_token().unwrap(), Token::Where);
        assert_eq!(lexer.next_token().unwrap(), Token::Eof);
    }

    #[test]
    fn test_identifiers() {
        let mut lexer = PgLexer::new("user_id userName");
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier);
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier);
    }

    #[test]
    fn test_numbers() {
        let mut lexer = PgLexer::new("123 45.67");
        assert_eq!(lexer.next_token().unwrap(), Token::Number);
        assert_eq!(lexer.next_token().unwrap(), Token::Number);
    }

    #[test]
    fn test_operators() {
        let mut lexer = PgLexer::new("= != < > <= >= + - * /");
        assert_eq!(lexer.next_token().unwrap(), Token::Eq);
        assert_eq!(lexer.next_token().unwrap(), Token::Ne);
        assert_eq!(lexer.next_token().unwrap(), Token::Lt);
        assert_eq!(lexer.next_token().unwrap(), Token::Gt);
        assert_eq!(lexer.next_token().unwrap(), Token::Le);
        assert_eq!(lexer.next_token().unwrap(), Token::Ge);
        assert_eq!(lexer.next_token().unwrap(), Token::Plus);
        assert_eq!(lexer.next_token().unwrap(), Token::Minus);
        assert_eq!(lexer.next_token().unwrap(), Token::Star);
        assert_eq!(lexer.next_token().unwrap(), Token::Slash);
    }

    #[test]
    fn test_simple_query() {
        let sql = "SELECT id, name FROM users WHERE id > 100";
        let mut lexer = PgLexer::new(sql);

        assert_eq!(lexer.next_token().unwrap(), Token::Select);
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier); // id
        assert_eq!(lexer.next_token().unwrap(), Token::Comma);
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier); // name
        assert_eq!(lexer.next_token().unwrap(), Token::From);
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier); // users
        assert_eq!(lexer.next_token().unwrap(), Token::Where);
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier); // id
        assert_eq!(lexer.next_token().unwrap(), Token::Gt);
        assert_eq!(lexer.next_token().unwrap(), Token::Number); // 100
        assert_eq!(lexer.next_token().unwrap(), Token::Eof);
    }
}
