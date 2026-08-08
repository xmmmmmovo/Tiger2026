//! The Tiger compiler 入口(对应 Java 版 `src/Tiger.java`)。
//!
//! 流程:初始化日志 → clap 解析命令行 → 无文件名则静默退出 →
//! 写入全局配置 → 解析文件 → 按错误变体统一处理退出码。

use std::path::Path;
use std::process::ExitCode;

use clap::Parser;
use log::debug;
use tiger::control::{Control, cli::Cli};
use tiger::parser;
use tiger::util::Result;

fn main() -> ExitCode {
    env_logger::init();

    // 解析失败时 clap 已打印错误与 usage;退出码 1,与 Java 版 `error()` 一致
    //(含 `-h/--help`,Java 版打印 usage 后也以 1 退出)。
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            let _ = e.print();
            return ExitCode::FAILURE;
        }
    };

    // 没有输入文件,静默退出(与 Java 版一致)。
    let Some(file) = cli.file else {
        return ExitCode::SUCCESS;
    };

    // 全局配置只写一次;`--dump` 取值已在 clap 阶段校验为 "token"。
    Control::init(Control { dump_token: cli.dump.is_some() });

    match run(&file) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

/// 编译管线(Lab1 阶段:词法 + 语法,parse-only)。
fn run(file: &Path) -> Result<()> {
    let program = parser::parse_file(file)?;
    debug!("parse ok");
    // 后续 Lab:语义检查(checker)、CFG、代码生成……
    let _ = program;
    Ok(())
}
