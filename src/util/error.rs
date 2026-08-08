//! 编译器错误类型(对应 Java 版 `util/Error.java`)。
//!
//! Java 版用 `System.exit(1)` + 打印的方式报错;这里统一用 `Result<T, Error>`
//! 显式传播,由 `main()` 一次性按变体处理退出码。红色样式保留 Java 版风格。
//!
//! 课程练习占位(Java 版 `util/Todo.java` 的 `throw new Todo()`)**不设专用变体**:
//! Java 的 `Todo` 是未捕获的 `AssertionError`,语义就是"直接崩溃";
//! Rust 侧直接用标准宏 `todo!("Lab2: ...")` / `unimplemented!("...")`(panic)
//! 即可,panic 消息自带精确位置。测试断言"练习还没做"用 `#[should_panic]`
//! 或 `std::panic::catch_unwind`(见 docs/03 第 11 节偏差 #8)。

use thiserror::Error;

/// Tiger 编译器的统一错误类型。
#[derive(Debug, Error)]
pub enum Error {
    /// 编译器错误(词法/语法/后续 Lab 的语义错误),带 1-based 行列位置。
    ///
    /// 与 Java 版 `Error.java` 的打印格式一致:
    /// 红色下划线 "Compiler error" + 错误信息 + 位置。
    #[error("\x1b[31;4mCompiler error\x1b[0m: {msg} (row {row}, col {col})")]
    Compile { msg: String, row: u32, col: u32 },

    /// 文件系统等外部 I/O 错误(对应 Java 版直接抛出的裸异常)。
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// 编译管线各阶段的统一返回类型。
pub type Result<T> = std::result::Result<T, Error>;
