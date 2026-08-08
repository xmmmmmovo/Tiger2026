//! 全局编译控制(对应 Java 版 `control/Control.java`)。
//!
//! Java 版是静态可变标志;这里用 `OnceLock` 在启动时一次性写入、
//! 之后全局只读,消除可变静态状态,同时保留"全局标志"的简单性。

pub mod cli;

use std::sync::OnceLock;

/// 全局只读配置,启动时由 `main()` 调用 [`Control::init`] 写入。
#[derive(Debug, Default)]
pub struct Control {
    /// `--dump token`:词法分析时逐行打印每个 token。
    pub dump_token: bool,
    // 后续 Lab:-trace 各 pass 开关、-alloc 寄存器分配策略、-codegen 后端选择……
}

static CONTROL: OnceLock<Control> = OnceLock::new();

impl Control {
    /// 启动时初始化全局配置。重复调用以第一次为准。
    pub fn init(control: Control) {
        let _ = CONTROL.set(control);
    }

    /// 读取全局配置;未初始化时返回默认值
    /// (这样测试可以直接驱动 lexer/parser,无需先初始化)。
    pub fn get() -> &'static Control {
        CONTROL.get_or_init(Control::default)
    }
}
