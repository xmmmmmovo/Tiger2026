//! 语法分析(对应 Java 版 `parser/` 包)。

// 模块名与 Java 包内类名一一对应,刻意保留 `parser::parser::Parser` 的映射
#[allow(clippy::module_inception)]
pub mod parser;

pub use parser::{Parser, parse_file};
