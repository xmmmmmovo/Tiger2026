//! 词法分析(对应 Java 版 `lexer/` 包)。

// 模块名与 Java 包内类名一一对应,刻意保留 `lexer::lexer::Lexer` 的映射
#[allow(clippy::module_inception)]
pub mod lexer;
pub mod token;

pub use lexer::Lexer;
pub use token::{Kind, Token};
