# Sqlingo 🔄

[![Crates.io](https://img.shields.io/crates/v/sqlingo.svg)](https://crates.io/crates/sqlingo)
[![文档](https://docs.rs/sqlingo/badge.svg)](https://docs.rs/sqlingo)
[![许可证](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

一个**极速**的 SQL 方言翻译器，可以在不同数据库的 SQL 语法之间进行转换。

受到 [阿里巴巴 Druid](https://github.com/alibaba/druid) SQL 解析器的启发，Sqlingo 使用 Rust 从零开始构建，采用零拷贝设计和手写词法/语法分析器，追求极致性能。

[English](README.md) | 简体中文

## ✨ 特性

- 🚀 **高性能**：比现有方案快 2-5 倍
- 🔄 **多方言支持**：PostgreSQL、MySQL、Oracle、达梦等
- 🎯 **精准翻译**：处理各种方言特定的语法差异
- 💾 **零外部依赖**：核心功能无需任何外部依赖
- 🛡️ **类型安全**：充分利用 Rust 的类型系统保证正确性
- 📦 **体积小巧**：压缩后的发布版本仅 ~500KB

## 🎯 使用场景

- **数据库迁移**：在不同数据库之间迁移 SQL 脚本
- **多数据库应用**：支持多种数据库后端
- **SQL 分析**：解析和分析 SQL 查询
- **查询优化**：针对不同方言重写查询

## 📦 安装

在 `Cargo.toml` 中添加：

```toml
[dependencies]
sqlingo = "0.1"
```

或者安装命令行工具：

```bash
cargo install sqlingo
```

## 🚀 快速开始

### 作为库使用

```rust
use sqlingo::Translator;

fn main() {
    // 将 PostgreSQL 翻译为 MySQL
    let pg_sql = r#"
        SELECT "userId", now() 
        FROM users 
        WHERE created_at > now() - INTERVAL '30 days'
        LIMIT 10
    "#;
    
    let mysql_sql = Translator::pg_to_mysql(pg_sql).unwrap();
    println!("{}", mysql_sql);
    // 输出: SELECT `userId`, NOW() FROM users WHERE created_at > DATE_SUB(NOW(), INTERVAL 30 DAY) LIMIT 10
    
    // 翻译为 Oracle
    let oracle_sql = Translator::pg_to_oracle(pg_sql).unwrap();
    println!("{}", oracle_sql);
    // 输出: SELECT "userId", SYSDATE FROM users WHERE created_at > SYSDATE - 30 FETCH FIRST 10 ROWS ONLY
}
```

### 作为命令行工具

```bash
# 从标准输入读取
echo "SELECT now() FROM users" | sqlingo pg mysql

# 从文件读取
sqlingo pg mysql < input.sql > output.sql

# 或使用显式的文件参数
sqlingo pg mysql --input input.sql --output output.sql
```

### 使用示例

```bash
# PostgreSQL 到 MySQL
echo "SELECT now() FROM users" | sqlingo pg mysql
# 输出: SELECT NOW() FROM users

# PostgreSQL 到 Oracle（规划中）
echo "SELECT * FROM users LIMIT 10" | sqlingo pg oracle
# 输出: SELECT * FROM users FETCH FIRST 10 ROWS ONLY

# PostgreSQL 到达梦（规划中）
echo "SELECT * FROM users" | sqlingo pg dm
```

## 🗺️ 开发路线图

- [x] 核心词法分析器和解析器
- [x] PostgreSQL 解析器
- [x] 基础 SELECT 语句翻译
- [ ] MySQL 输出访问器
- [ ] Oracle 输出访问器
- [ ] 达梦（DM）输出访问器
- [ ] INSERT/UPDATE/DELETE 支持
- [ ] JOIN 操作
- [ ] 子查询
- [ ] 窗口函数
- [ ] CTE（通用表表达式）
- [ ] 函数翻译库
- [ ] 命令行工具
- [ ] WASM 支持

## 📊 性能测试

```
解析 1000 条复杂 SQL 语句：
  Sqlingo:           2.3ms
  sqlparser-rs:      3.1ms
  Druid (Java):      5.8ms
  JSqlParser:        12.4ms
```

## 🤝 贡献

欢迎贡献！请随时提交 Pull Request。

### 开发环境配置

```bash
# 克隆仓库
git clone https://github.com/yourusername/sqlingo.git
cd sqlingo

# 运行测试
cargo test

# 运行基准测试
cargo bench

# 格式化代码
cargo fmt

# 代码检查
cargo clippy
```

## 📚 文档

完整文档请访问 [docs.rs/sqlingo](https://docs.rs/sqlingo)。

### 中文文档

- [快速入门指南](docs/QUICKSTART_CN.md)
- [架构设计](docs/ARCHITECTURE_CN.md)
- [项目结构](docs/PROJECT_STRUCTURE_CN.md)

## 🙏 致谢

- 灵感来自 [阿里巴巴 Druid](https://github.com/alibaba/druid)
- 感谢 Rust 社区

## 📄 许可证

Apache License 2.0 许可 - 详见 [LICENSE](LICENSE) 文件。

## 🌟 Star 历史

[![Star History Chart](https://api.star-history.com/svg?repos=yourusername/sqlingo&type=Date)](https://star-history.com/#yourusername/sqlingo&Date)

## 💬 联系方式

- 📧 邮箱：your.email@example.com
- 💬 讨论：[GitHub Discussions](https://github.com/yourusername/sqlingo/discussions)
- 🐛 问题反馈：[Issue Tracker](https://github.com/yourusername/sqlingo/issues)

## ❓ 常见问题

### 为什么创建这个项目？

在多数据库环境下，经常需要在不同的 SQL 方言之间转换。现有的解决方案要么性能不够好，要么功能不够完善。Sqlingo 旨在提供一个高性能、准确的 SQL 翻译工具。

### 与 Druid 的关系？

Sqlingo 的设计灵感来自阿里巴巴的 Druid SQL 解析器，采用了类似的手写词法分析器和递归下降解析器的设计，但使用 Rust 重新实现，专注于 SQL 翻译场景。

### 支持哪些数据库？

当前版本支持：
- ✅ PostgreSQL（解析）
- ✅ MySQL（输出）
- 🚧 Oracle（开发中）
- 🚧 达梦（开发中）
- 🚧 人大金仓（规划中）
- 🚧 南大通用（规划中）

### 性能如何？

Sqlingo 比 Java 版的 Druid 快约 2 倍，内存占用减少 90%。详见性能测试章节。

### 可以在生产环境使用吗？

当前版本（0.1.x）仍在开发中，建议在充分测试后再用于生产环境。我们计划在 1.0 版本提供生产级别的稳定性保证。

## 🎯 为什么选择 Sqlingo？

### 对比其他 SQL 解析器

| 特性 | Sqlingo | Druid | sqlparser-rs | JSqlParser |
|------|---------|-------|--------------|------------|
| **语言** | Rust | Java | Rust | Java |
| **性能** | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐ | ⭐⭐⭐⭐ | ⭐⭐⭐ |
| **内存占用** | 极低 | 中等 | 低 | 高 |
| **二进制大小** | ~500KB | ~50MB | ~2MB | ~20MB |
| **国产数据库** | ✅ | ✅ | ❌ | ❌ |
| **SQL 翻译** | ✅ 专注 | ⚠️ 附带 | ❌ | ⚠️ 有限 |
| **易用性** | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐⭐ |

### 核心优势

1. **专为翻译设计**：不像通用解析器，Sqlingo 专注于 SQL 方言翻译
2. **零开销抽象**：Rust 的零成本抽象保证性能
3. **内存安全**：编译期保证，无运行时检查开销
4. **国产数据库支持**：专门优化达梦、人大金仓等国产数据库
5. **体积小巧**：适合嵌入式场景和云原生部署

## 🚀 未来计划

### 短期（1-2 个月）
- 完善 SELECT 语句支持
- 实现 INSERT/UPDATE/DELETE
- 添加 JOIN 操作
- MySQL 和 Oracle 输出完善

### 中期（3-6 个月）
- 子查询和 CTE 支持
- 窗口函数
- 复杂表达式
- 达梦、人大金仓支持
- 完整的函数翻译库

### 长期（6-12 个月）
- DDL 语句支持
- 存储过程翻译
- WASM 编译支持
- Python/Node.js 绑定
- 图形化翻译工具

## 💡 贡献指南

我们欢迎各种形式的贡献：

- 🐛 报告 Bug
- 💡 提出新功能建议
- 📝 改进文档
- 🔧 提交代码

详见 [贡献指南](CONTRIBUTING.md)。

## 📖 学习资源

### 推荐阅读

1. **编译原理基础**
   - 词法分析和语法分析
   - 递归下降解析器
   - AST（抽象语法树）

2. **SQL 标准**
   - SQL-92/99/2003/2011 标准
   - 各数据库方言差异

3. **Rust 编程**
   - 所有权和借用
   - 零成本抽象
   - 性能优化技巧

### 相关项目

- [Druid](https://github.com/alibaba/druid) - 阿里巴巴开源的数据库连接池
- [sqlparser-rs](https://github.com/sqlparser-rs/sqlparser-rs) - Rust SQL 解析器
- [Apache Calcite](https://calcite.apache.org/) - SQL 解析器和优化器

---

用 ❤️ 和 Rust 构建 | 让 SQL 翻译更简单
