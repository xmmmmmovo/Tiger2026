//! The Tiger compiler: a MiniJava compiler framework written in Rust.
//!
//! 这是 USTC 课程 Java 版 MiniJava 编译器框架的 Rust 改写。
//! 模块划分与 Java 版一一对应,方便对照学习与后续 Lab 移植:
//!
//! - `control` — 命令行解析与全局配置(对应 `control/CommandLine.java`、`control/Control.java`)
//! - `lexer`   — 词法分析(对应 `lexer/Token.java`、`lexer/Lexer.java`)
//! - `parser`  — 递归下降语法分析(对应 `parser/Parser.java`)
//! - `ast`     — MiniJava 抽象语法树与打印(对应 Lab2 的 `ast/Ast.java`,Lab1 提前建立)
//! - `util`    — 错误类型与源码位置(对应 `util/Error.java`;练习点用 `todo!()` 宏)
//!
//! 设计文档见 `docs/`,整体方案详见 `docs/03-Rust改写设计方案.md`。

pub mod ast;
pub mod control;
pub mod lexer;
pub mod parser;
pub mod util;
