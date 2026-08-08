# Tiger 编译器(Rust 改写)

**Tiger** 的 Rust 改写版。

Based on the [Tiger compiler](https://github.com/bjhua/tiger).

Tiger 是一个 **MiniJava** 编译器。MiniJava 是 Appel 教材《Modern Compiler Implementation in Java》配套的教学语言,是 Java 的一个子集。课程共 7 个 Lab,从词法分析逐步演进到带 SSA 优化与 GC 的 x64 后端。

## 仓库结构

```text
Tiger2026/
├── docs/       # 项目分析文档与 Rust 改写设计方案
├── README.md   # 本文件
└── tiger/      # Java 版编译器(嵌套 git 仓库,仅作参照,不随本仓库跟踪)
```

> Rust 版源码(根目录 `src/`、`tests/`、`benchmarks/`)尚未创建,项目布局与实施计划见 [docs/03-Rust改写设计方案.md](docs/03-Rust改写设计方案.md)。

## 文档索引

- [01 项目总览与仓库结构](docs/01-项目总览与仓库结构.md)
- [02 Java 源码逐文件分析](docs/02-Java源码逐文件分析.md)
- [03 Rust 改写设计方案](docs/03-Rust改写设计方案.md)

## 当前状态

- 已完成:Java 版源码逐文件分析、Rust 改写设计
- 进行中:Lab1(词法 + 语法)的 Rust 实现

## 构建与测试(规划)

```bash
cargo build
cargo test
```
