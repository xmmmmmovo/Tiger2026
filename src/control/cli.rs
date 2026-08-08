//! 命令行解析(对应 Java 版 `control/CommandLine.java`)。
//!
//! 用 clap derive 实现:参数定义即结构体,`-h/--help`、usage 由 clap 自带,
//! 后续 Lab 的 `-codegen`/`-alloc`/`-trace`/`-o` 直接往 [`Cli`] 加字段即可。

use std::path::PathBuf;

use clap::Parser;

/// The Tiger compiler. Copyright (C) 2013-, SSE of USTC.
#[derive(Parser, Debug)]
#[command(name = "Tiger", version, about)]
pub struct Cli {
    /// dump tokens from lexical analysis(仅支持 "token")
    #[arg(long, value_name = "token", value_parser = parse_dump)]
    pub dump: Option<String>,

    /// 待编译的 MiniJava 源文件(缺省时静默退出,与 Java 版行为一致)
    pub file: Option<PathBuf>,
}

/// 校验 `--dump` 的取值,对齐 Java 版 `CommandLine`:只支持 "token"。
fn parse_dump(s: &str) -> Result<String, String> {
    if s == "token" {
        Ok(s.to_string())
    } else {
        Err(format!("unknown argument: {s}"))
    }
}
