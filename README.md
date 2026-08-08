# Tiger2026

Rust 版 **MiniJava 编译器框架**(Tiger),由 USTC 课程 Java 版框架改写而来,
用于学习编译原理。整体设计方案见 [`docs/`](docs/),Java 参照实现保留在 `tiger/`。

## 当前进度:Lab1(词法 + 语法,parse-only)

- 词法分析覆盖标准 MiniJava 全部 token(含 `System.out.println` 拆为 3 个 token、
  `//` 行注释),token 带 1-based 行列号;
- 递归下降语法分析,产出完整 AST(带 `class` 位置),语法错误带行列位置;
- `benchmarks/` 全部 38 个 MiniJava 程序 parse-only 通过,含 Monster 系列
  (Monster.java 10 万行 / 2.4MB,秒级解析);
- 后续 Lab 的练习点将以 `todo!("Lab2: ...")` 宏标记(panic,消息自带位置;当前 Lab1 无练习点)。

## 构建与运行

```bash
cargo build --release          # 构建
cargo test                     # 单元 + 集成测试

cargo run --release -- Foo.java                    # 解析,成功打印 "parse ok"
cargo run --release -- --dump token Foo.java       # 词法分析并打印 token 流
RUST_LOG=tiger=debug cargo run --release -- Foo.java  # 打开日志
python3 benchmarks/test_all.py # 全部 benchmark parse-only 回归(先 build --release)
```

命令行解析用 clap:无输入文件时静默退出;`-h/--help` 查看帮助;
`--dump` 仅接受 `token`(与 Java 版 `-dump token` 行为对齐)。

## 模块结构(与 Java 版一一对应)

| 目录 | 对应 Java 文件 | 职责 |
|------|----------------|------|
| `src/main.rs` | `src/Tiger.java` | 入口:命令行 → 编译管线 → 退出码 |
| `src/control/` | `control/CommandLine.java`、`Control.java` | clap 参数定义 + 全局只读配置 |
| `src/lexer/` | `lexer/Token.java`、`Lexer.java` | Token/Kind + 词法分析器 |
| `src/parser/` | `parser/Parser.java` | 递归下降解析器,返回 AST |
| `src/ast/` | (Lab2 的 `ast/Ast.java`) | MiniJava AST 枚举 + 打印 |
| `src/util/` | `util/Error.java` | 错误类型(thiserror,红色风格)与源码位置;练习点用 `todo!()` 宏 |
| `tests/` | `test/` | 集成测试(lexer / parser / ast_pretty) |
| `benchmarks/` | `benchmark/` | 回归测试程序 + `test_all.py` |

## 设计要点

- **错误传播**:`Result<T, util::Error>` 贯穿全管线,替代 Java 版
  `System.exit(1)` 散落调用;`Error::Compile` 带行列位置,
  `Error::Io` 包装文件错误;练习点用 `todo!()` 宏标记;
- **表达式优先级链**:`&& → < → + - → * → ! 与后缀链 → 原子`,
  修正了 Java 版 Parser 注释中的文法笔误;
- **不移植 C 运行时**:Java 版 Lab5/6 的 `runtime.c`/`gc.c` 不引入、
  不编译进二进制(后续需要时手写);SLP 练习不移植。
