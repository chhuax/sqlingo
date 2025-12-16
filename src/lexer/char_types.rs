//! 字符类型工具函数
//!
//! 基于阿里巴巴 Druid 的 CharTypes 优化设计
//! 使用常量函数和内联优化实现零开销的字符分类

/// 检查字符是否是标识符的合法首字符
/// 
/// SQL 标识符必须以字母或下划线开头
/// 
/// # 示例
/// ```
/// assert!(is_identifier_start('a'));
/// assert!(is_identifier_start('_'));
/// assert!(!is_identifier_start('1')); // 数字不能作为首字符
/// ```
#[inline(always)]
pub const fn is_identifier_start(ch: char) -> bool {
    matches!(ch, 'a'..='z' | 'A'..='Z' | '_')
}

/// 检查字符是否是标识符的合法字符
/// 
/// 标识符可以包含字母、数字、下划线和美元符号
/// 注意：首字符有额外限制（见 is_identifier_start）
/// 
/// # 示例
/// ```
/// assert!(is_identifier_char('a'));
/// assert!(is_identifier_char('1')); // 非首字符可以是数字
/// assert!(is_identifier_char('_'));
/// assert!(is_identifier_char('$')); // 某些数据库支持
/// ```
#[inline(always)]
pub const fn is_identifier_char(ch: char) -> bool {
    matches!(ch, 'a'..='z' | 'A'..='Z' | '0'..='9' | '_' | '$')
}

/// 检查字符是否是数字
/// 
/// 用于扫描数字字面量
#[inline(always)]
pub const fn is_digit(ch: char) -> bool {
    matches!(ch, '0'..='9')
}

/// 检查字符是否是空白字符
/// 
/// 包括空格、制表符、换行符和回车符
/// 在词法分析时会跳过这些字符
#[inline(always)]
pub const fn is_whitespace(ch: char) -> bool {
    matches!(ch, ' ' | '\t' | '\n' | '\r')
}

/// 检查字符是否是引号字符
/// 
/// 用于识别字符串字面量的开始
/// 支持单引号、双引号和反引号
#[inline(always)]
pub const fn is_quote(ch: char) -> bool {
    matches!(ch, '\'' | '"' | '`')
}

/// FNV-1a 哈希算法（类似 Druid 的实现）
/// 
/// 这个哈希函数用于快速匹配关键字，避免字符串分配
/// FNV-1a 是一个非常快的哈希算法，特别适合短字符串
/// 
/// # 工作原理
/// 1. 从基础偏移量开始
/// 2. 对每个字节：先异或，后乘以质数
/// 3. 这样可以在扫描标识符的同时计算哈希值
/// 
/// # 性能优势
/// - 编译期计算：可以在编译时预计算关键字哈希
/// - O(n) 复杂度：只需遍历一次字符串
/// - 零分配：不需要创建新的字符串对象
/// 
/// # 示例
/// ```
/// const SELECT_HASH: u64 = fnv1a_hash("select");
/// // 在运行时可以快速比较
/// if hash == SELECT_HASH { /* 这是 SELECT 关键字 */ }
/// ```
#[inline]
pub const fn fnv1a_hash(s: &str) -> u64 {
    // FNV-1a 常量
    const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;  // 初始哈希值
    const FNV_PRIME: u64 = 0x100000001b3;              // FNV 质数
    
    let bytes = s.as_bytes();
    let mut hash = FNV_OFFSET_BASIS;
    let mut i = 0;
    
    // 对每个字节进行哈希计算
    while i < bytes.len() {
        hash ^= bytes[i] as u64;              // 异或操作
        hash = hash.wrapping_mul(FNV_PRIME);  // 乘以质数（处理溢出）
        i += 1;
    }
    
    hash
}

/// 将字符转换为小写（针对 ASCII 优化）
/// 
/// 这个函数比标准库的 to_lowercase 更快，因为：
/// 1. 只处理 ASCII 字符
/// 2. 使用简单的算术运算
/// 3. 可以内联
/// 
/// # 注意
/// 对于非 ASCII 字符，直接返回原字符
#[inline(always)]
pub const fn to_lowercase(ch: char) -> char {
    if ch >= 'A' && ch <= 'Z' {
        // ASCII 大写字母到小写字母相差 32
        ((ch as u8) + 32) as char
    } else {
        ch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_identifier_start() {
        assert!(is_identifier_start('a'));
        assert!(is_identifier_start('Z'));
        assert!(is_identifier_start('_'));
        assert!(!is_identifier_start('0'));
        assert!(!is_identifier_start(' '));
    }

    #[test]
    fn test_is_identifier_char() {
        assert!(is_identifier_char('a'));
        assert!(is_identifier_char('Z'));
        assert!(is_identifier_char('0'));
        assert!(is_identifier_char('_'));
        assert!(is_identifier_char('$'));
        assert!(!is_identifier_char(' '));
        assert!(!is_identifier_char('-'));
    }

    #[test]
    fn test_fnv1a_hash() {
        // Hash values should be consistent
        assert_eq!(fnv1a_hash("select"), fnv1a_hash("select"));
        assert_ne!(fnv1a_hash("select"), fnv1a_hash("insert"));
    }
}
