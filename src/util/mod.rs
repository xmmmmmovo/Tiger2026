//! 公共工具类型(对应 Java 版 `util/` 包)。

pub mod error;
pub mod span;

pub use error::{Error, Result};
pub use span::Span;
