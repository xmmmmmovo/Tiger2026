//! 源码位置(1-based 行列号)。

/// 源码中的一个位置,或一个 AST 节点的起始位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    /// 行号,从 1 开始。
    pub row: u32,
    /// 列号,从 1 开始。
    pub col: u32,
}

impl Span {
    /// 创建一个位置。
    pub fn new(row: u32, col: u32) -> Self {
        Span { row, col }
    }
}
