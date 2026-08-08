# 03 Rust 改写设计方案

> 本文件给出把 `tiger/`(Java 版 MiniJava 编译器框架)用 Rust 在**仓库根目录**改写的完整设计方案。
> 这是"实现思路"文档,供评审微调;**确认后再开始写代码**。

---

## 1. 改写目标与原则

1. **结构对应**:模块划分与 Java 版一一对应(`control`/`lexer`/`parser`/`ast`/`util`,未来加 `checker`/`cfg`/`codegen`/`regalloc`/`ssa`),方便对照学习与后续 Lab 移植。
2. **Rust 原生风格**:不照搬 Java 的面向对象习惯,而是用 Rust 的惯用法:
   - AST 用 `enum`(Java 的 sealed interface + record 天然对应);
   - 错误用 `Result<T, Error>` 显式传播(替代 Java 的 `System.exit(1)` 和异常);
   - pass 之间用纯函数/结构体方法,不共享全局可变状态。
3. **保持"课程框架"性质**:保留练习点标记(`todo!()` 宏),让后续 Lab 的习题体验与 Java 版一致(是否补全 Lab1 的所有占位,见第 9 节决策点 D1)。
4. **最小依赖**:核心编译管线**只用标准库**;第三方库仅在有明确收益时引入,且只用众所周知的库。
5. **可回归**:测试以 benchmark 回归体系为主,`cargo test` 一键可跑。
6. **不移植 SLP**:Java 版 `slp/` 是入门热身练习(用户此前已实现过),Rust 改写中**整体删除**,不作为交付内容。

## 2. 技术选型

### 2.1 语言与工具链

| 项 | 选择 | 说明 |
|----|------|------|
| Edition | 2021 | 稳定、兼容性最好 |
| 构建 | Cargo,单 crate(库 + 二进制) | 见 2.2 |
| 平台 | Windows 开发 + WSL 验证 | 后续产出可执行文件后需要 gcc 链接(见 6.4) |

### 2.2 单 crate,`lib.rs` + `main.rs`

```text
src/lib.rs    ← 库入口,导出全部模块(集成测试直接调用)
src/main.rs   ← 薄二进制,只做:解析命令行 → 调用库 → 处理退出码
```

- 好处:集成测试可以 `use tiger::lexer::...` 直接驱动编译管线,不用反复 spawn 进程;未来如果模块膨胀(SSA 等),再拆 workspace 也容易。
- 单 crate 足够,不搞 workspace。

### 2.3 第三方依赖(决策点 D2)

| crate | 用途 | 建议 |
|-------|------|------|
| `log` + `env_logger` | 日志/跟踪(`RUST_LOG=tiger=debug` 控制),对应 Java 版后续 Lab 的 `util/Trace` 与 `-trace` 选项 | ✅ 引入 |
| `clap` | 命令行解析(derive) | ✅ 引入。CLI 不是教学重点,用社区标准库;教学价值留给编译器本身 |
| `tokio` | 异步运行时 | ❌ 刻意不用。编译器是天然的顺序管线,无任何 I/O 并发,引入异步只会增加复杂度。用户提到的 tokio 属于"众所周知"的库,但这里不适用 |
| `thiserror` | 派生错误类型 | ✅ 引入。`#[derive(Error)]` + `#[error(..)]` 声明式定义 Display,保留红色风格 |

结论:核心编译逻辑只用标准库;第三方依赖共四个 —— `clap`(CLI)、`log` + `env_logger`(日志)、`thiserror`(错误类型)。**不需要 `cc`/`build.rs`**:Java 版后续 Lab 的 C 运行时(runtime.c、gc.c)不移植、不编译进二进制(见第 8 节)。

## 3. 根目录项目布局

```text
Tiger2026/
├── Cargo.toml
├── src/
│   ├── main.rs              # 入口(对应 Tiger.java)
│   ├── lib.rs               # 模块声明 + 公共 API
│   ├── control/
│   │   ├── mod.rs           # Control 全局配置(对应 Control.java)
│   │   └── cli.rs           # clap 参数定义(对应 CommandLine.java)
│   ├── lexer/
│   │   ├── mod.rs
│   │   ├── token.rs         # Token 与 Kind(对应 Token.java)
│   │   └── lexer.rs         # 词法分析器(对应 Lexer.java)
│   ├── parser/
│   │   └── parser.rs        # 递归下降解析器(对应 Parser.java)
│   ├── ast/
│   │   ├── mod.rs           # MiniJava AST 枚举(对应 Lab2 的 ast/Ast.java,Lab1 即建立)
│   │   └── pretty.rs        # AST 打印(对应 ast/PrettyPrinter.java)
│   └── util/
│       ├── mod.rs           # 公共类型
│       ├── error.rs         # 错误类型(对应 Error.java + Todo.java)
│       └── span.rs          # 源码位置(row/col)(未来扩展)
├── tests/                   # 集成测试(对应 test/)
│   ├── lexer.rs
│   └── parser.rs
├── benchmarks/              # MiniJava 测试程序(从 tiger/benchmark 迁移,见 D4)
│   └── test_all.py          # 回归驱动(适配 Rust 二进制)
└── docs/                    # 本系列文档
```

## 4. Java → Rust 逐文件映射表

| Java 文件 | Rust 文件 | 对应方式 |
|-----------|-----------|----------|
| `Tiger.java` | `src/main.rs` | `main()`:解析参数 → 打开文件 → `Parser::parse()` → 退出码 |
| `control/CommandLine.java` | `src/control/cli.rs` | clap derive 的 `Cli` 结构体;选项直接映射 `Control` 字段(见 5.2) |
| `control/Control.java` | `src/control/mod.rs` | `Control` 结构体 + `OnceLock<Control>` 全局只读实例 |
| `lexer/Token.java` | `src/lexer/token.rs` | `enum Kind` + `struct Token { kind, lexeme: Option<String>, row, col }`,`impl Display` |
| `lexer/Lexer.java` | `src/lexer/lexer.rs` | `struct Lexer { chars: Vec<char>, pos, row, col }`,`next_token() -> Result<Token, Error>` |
| `parser/Parser.java` | `src/parser/parser.rs` | 同名方法族,返回 `Result<ast::Program, Error>`;`eat_token` 返回错误而非打印退出 |
| `util/Error.java` | `src/util/error.rs` | `enum Error` + 红色 `Display`(见 5.1) |
| `util/Todo.java` | — | `todo!()` 宏(panic),不设专用错误变体(见 5.1 与 11 节偏差 #8) |
| `slp/*`、`test/slptest/TestSlp.java` | — | **不移植**(用户此前已实现过 SLP,整体删除) |
| `benchmark/*.java` | `benchmarks/*.java` | 原样迁移,内容不动 |
| `benchmark/test_all.py` | `benchmarks/test_all.py` | 编译命令换成 Rust 二进制(见 6.3) |
| `build.gradle` / `settings.gradle` | `Cargo.toml` | 不再需要 |

## 5. 核心设计要点

### 5.1 错误处理(util)

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    /// 编译器错误(替代 Error.java),红色风格保留 Java 版样式
    #[error("\x1b[31;4mCompiler error\x1b[0m: {msg} (row {row}, col {col})")]
    Compile { msg: String, row: u32, col: u32 },
    /// 文件系统/外部命令错误(替代 Java 的裸异常)
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
pub type Result<T> = std::result::Result<T, Error>;
```

- `Display` 由 `#[derive(Error)]` 生成,颜色信息直接写进 `#[error(..)]` 模板,终端友好;`Io` 带 `#[from]`,`?` 自动转换;
- **课程练习占位不设专用变体**:Java 的 `Todo` 是未捕获的 `AssertionError`,语义就是"直接崩溃"——Rust 侧直接用标准宏 `todo!("Lab2: ...")` / `unimplemented!("...")`(panic),panic 消息自带精确位置,行为与原版等价;测试断言"这道练习还没做"用 `#[should_panic]` 或 `catch_unwind`(见第 11 节偏差 #8);
- `main()` 里统一处理:`Err(Error::Compile{..})` 打印错误 + 位置后退出码 1;`Error::Io` 同理;练习点 panic 由运行时打印后以退出码 101 结束。
- Java 版"打印后 `System.exit(1)`"的散落调用,在 Rust 里全部收敛为 `Result` 传播。

### 5.2 命令行(control,用 clap)

依赖 `clap = { version = "4", features = ["derive"] }`,参数定义即结构体:

```rust
#[derive(Parser, Debug)]
#[command(name = "Tiger", about = "The Tiger compiler. Copyright (C) 2013-, SSE of USTC.")]
pub struct Cli {
    /// dump tokens from lexical analysis(仅支持 "token")
    #[arg(long, value_name = "token")]
    dump: Option<String>,

    /// 待编译的 MiniJava 源文件(缺省时静默退出,与 Java 版行为一致)
    file: Option<PathBuf>,
}
```

- `Cli::try_parse()` 解析;失败时 clap 打印错误 + usage,我们控制退出码为 1(与 Java 版 `error()` 一致);
- `file` 为可空位置参数:`None` → 静默返回(对齐 Java 版);
- `-dump token` 的值校验:`Some("token")` → `Control.dump_token = true`,其他值报错(对齐 Java 版);帮助用 clap 自带的 `-h/--help`;
- 后续 Lab 的 `-codegen`/`-alloc`/`-trace`/`-o` 直接往 `Cli` 加字段,并用 `value_parser` 限定枚举取值(如 `-alloc {linear|...}`);
- 顺带修掉 Java 版的问题:参数表与解析逻辑耦合、Bool 两次 switch 的冗余、`Kind` 枚举手动分发。

### 5.3 全局控制(control)

```rust
#[derive(Default)]
pub struct Control {
    pub dump_token: bool,
    // 未来: -trace 各 pass 开关、-alloc 策略、-codegen 后端选择……
}
static CONTROL: OnceLock<Control> = OnceLock::new();
pub fn get() -> &'static Control { CONTROL.get().expect("control not initialized") }
```

- 启动时 `Control::init(控制)` 一次性写入,之后全局只读——用 `OnceLock`(std 1.70+)而不是 `static mut`,消除 Java 版静态可变的隐患,同时保持"全局标志"的简单性。

### 5.4 词法分析(lexer)

- **Token**:

```rust
pub enum Kind {
    // 关键字
    Boolean, Class, Extends, False, If, Int, Length, Main, New,
    Public, Return, Static, String, System, This, True, Void, While,
    // 符号
    Assign, Add, And, Comma, Dot, Lbrace, Lbracket, Lparen,
    Lt, Minus, Not, Rbrace, Rbracket, Rparen, Semicolon, Times,
    // 其他
    Id, IntegerLit, Out, Println, Eof,
}
pub struct Token {
    pub kind: Kind,
    pub lexeme: Option<String>,   // ID 名 / 整数文本
    pub row: u32, pub col: u32,   // 1-based,不再允许 null
}
```

  > 覆盖标准 MiniJava 全部 token(含 `System`/`out`/`println` 作为多字符 token 或拆成 ID——实现时二选一,推荐把 `System.out.println` 作为 3 个 token:`System` `.` `out` `.` `println`(它们本身是合法的 `ID`/`DOT`/`ID`),这样语法规则更简单、与 Java 版 Parser 注释中的文法(`System.out.println(exp);`)一致)。

- **Lexer**:

```rust
pub struct Lexer { chars: Vec<char>, pos: usize, row: u32, col: u32 }
impl Lexer {
    pub fn new(source: &str) -> Self;      // 一次性读入,不再用流式
    pub fn next_token(&mut self) -> Result<Token, Error>;
}
```

- 一次性把源文件读成 `Vec<char>`(MiniJava 是 ASCII,但 `char` 让位置计算无歧义、教学直观),`pos` 游标 + `row`/`col` 随推进同步更新(`\n` 时 row+1、col 归 1);
- **Kind 的 `Display` 直接委托派生 `Debug`**:输出枚举变体名本身(如 `Kind::This` → `"This"`),不手写大写下划线映射表(`CLASS`/`ID` 等)——`format!("{:?}", kind)` 即变体名,零依赖;
- 跳过空白,识别:数字(`IntegerLit`)、标识符与关键字(查表)、`&&`/`==` 等双字符(注意 MiniJava 只有 `<`、`=`、`&&`、`!` 这几个,按标准文法实现,`==` 不在 MiniJava 里,不加)、单字符符号;
- 未知字符 → `Error::Compile { msg: "unexpected character", row, col }`;
- 关键字用 `match` 查表或 `phf`-free 的二分/哈希(`HashMap<&str, Kind>` 静态表,std 即可);
- 文件读取在 `parser::parse_file()` 里做:`fs::read_to_string` → `Error::Io` 包装。

### 5.5 语法分析(parser)+ AST(ast)

- 递归下降,方法与 Java 版同名;但**每个产生式返回 AST 节点**,而非"吃 token 完事":

```rust
// ast/mod.rs —— 完整 MiniJava AST(Lab2 的 Ast.java 提前到 Lab1 建立,见 D1)
pub enum Program { Program(MainClass, Vec<ClassDecl>) }
pub struct MainClass { name: Id, arg: Id, stm: Stm, span: Span }
pub struct ClassDecl { name: Id, parent: Option<Id>, vars: Vec<VarDecl>, methods: Vec<MethodDecl> }
pub struct MethodDecl { ret: Type, name: Id, params: Vec<(Type, Id)>, vars: Vec<VarDecl>, stms: Vec<Stm>, ret_exp: Exp }
pub enum Type { IntArray, Boolean, Int, Class(Id) }
pub enum Stm { Block(Vec<Stm>), If(Exp, Box<Stm>, Box<Stm>), While(Exp, Box<Stm>),
               Println(Exp), Assign(Id, Exp), AssignArray(Id, Exp, Exp) }
pub enum Exp { IntLit(i32), True, False, Id(Id), This, NewArray(Box<Exp>), NewObject(Id),
               Not(Box<Exp>), Op(Box<Exp>, BinOp, Box<Exp>), Index(Box<Exp>, Box<Exp>),
               Length(Box<Exp>), Call(Box<Exp>, Id, Vec<Exp>) }
```

- **优先级链**按标准 MiniJava 文法修正 Java 注释里的笔误:`Exp → AndExp(&& 循环)→ LtExp(< 循环)→ AddSubExp(+ - 循环)→ TimesExp(* 循环)→ NotExp(! 前缀 + 后缀链 [exp]/.length/.method(args))→ AtomExp(原子)`;
- `parse_file(path) -> Result<Program, Error>` 作为对外总入口(打开文件 → Lexer → Parser);
- 语法错误统一 `Error::Compile { msg: format!("Expects: {kind}, but got: {current}"), row, col }`——Java 版只打印不定位,这里补上位置信息;
- 每个 AST 节点带 `span`(起始 row/col),为 Lab2 的语义检查报错做准备。

### 5.6 入口(main.rs)

```text
main()
 ├─ 初始化 env_logger(读取 RUST_LOG)
 ├─ Cli::try_parse()(clap)
 │   ├─ 无文件名 → 静默返回(与 Java 一致)
 │   └─ 解析失败 → clap 报错 + usage,退出码 1
 ├─ parser::parse_file(&path)
 │   ├─ Ok(program) → (Lab1 阶段)打印"parse ok",退出码 0
 │   └─ Err(Compile{..}) → 打印错误+位置,退出码 1
 └─ 练习点 `todo!()` panic → 运行时打印,退出码 101
```

## 6. 测试策略

### 6.1 `cargo test`

| 测试文件 | 用例 | 说明 |
|----------|------|------|
| `tests/lexer.rs` | 各 token 类型/lexeme/行列号;`-dump` 输出格式;非法字符报错 | 新增 |
| `tests/parser.rs` | 合法 MiniJava 样例解析成功并产 AST;非法样例报错带位置;`benchmarks/` 全量 parse-only 回归 | 新增 |
| `tests/ast_pretty.rs` | AST 打印黄金输出(供 Lab2) | 新增 |

### 6.2 断言风格

- 黄金输出用 `assert_eq!` + 多行字符串,不引入 snapshot 库(如 insta),保持零依赖。

### 6.3 benchmark 回归(Lab1 阶段)

- `benchmarks/test_all.py` 改造点:
  1. 编译命令:`java -cp tiger-1.0.jar Tiger ...` → `cargo run --release -- <file>`(或直接调 `target/release/tiger`);
  2. Lab1 阶段**只做 parse-only 回归**:`tiger <file>` 退出码 0 即算"compile passed",不生成可执行文件(此时没有 `-codegen` 等选项,Monster 系列也一并测,验证大文件解析不爆栈);
  3. 进入 Lab4/5 后逐步开启"运行 + diff"分支,最终回到 Java 版脚本的完整语义(`total/OK/compile failed/run failed/result wrong`);
  4. 保留 `java <file>` 作为黄金参考(JDK 11+,与 Java 版一致)。
- **性能基线**(可选):Monster 系列在 Lab1 就应能秒级解析;若担心递归下降在 10 万层嵌套表达式上爆栈,可加 `stacker` crate 或调大主线程栈(`RUST_MIN_STACK`),但这属于优化项,先以 10 万行单方法(顺序语句,递归深度有限)为目标。

### 6.4 平台说明

- 开发在 Windows;纯解析测试 `cargo test` 在 Windows 原生全绿;
- **benchmark 回归建议在 WSL 里执行**(后续 Lab 产出可执行文件后需要 gcc 链接);Lab1 阶段只做 parse-only,不依赖 gcc。

## 7. 里程碑与实施顺序(Lab1)

按依赖顺序分为 4 步,每步可独立编译 + 测试:

1. **骨架**:`Cargo.toml`、`util`(Error/Span)、`control`(cli/Control)、`main.rs` 入口;`-h/--help`、`-dump` 可用;
2. **lexer**:Token 全量 + Lexer 完整实现(行列号)+ `tests/lexer.rs`;`-dump token` 输出与 Java 版同形状(`KIND: <lexeme|NONE>: at row R: at column C`),Kind 名为变体名;
3. **ast + parser**:MiniJava AST 枚举 + 全部产生式 + `tests/parser.rs`;`benchmarks/` parse-only 全量通过(含 Monster);
4. **benchmark 适配 + 文档**:`test_all.py` 改造、README(根目录)与 docs 补全。

预计代码量:Lab1 全量约 **1000~1400 行 Rust**(含测试)。

## 8. 后续 Lab 演进路线(Rust 版)

| Lab | Rust 新增模块 | 要点 |
|-----|---------------|------|
| Lab2 | `ast/`(补 span 与完整类型)、`checker/`(ClassTable、MethodTable、类型检查)、`util` 增加 `pass.rs`(pass 框架)、`id.rs`(符号,可先用 `String` 或 intern) | 语义检查产出错误带行列号;`ast/pretty.rs` 黄金输出测试 |
| Lab3 | `cfg/`(Translate、Liveness、ReachDef、AvailExp、ReachExp、ConstProp、CopyProp、Cse、DeadCode)、`util/graph.rs`(图结构,可自写)、`util/set.rs`(用 `HashSet`/`BitSet` 即可,不必复刻 `util/set/*`)、`util/dot.rs`(手写 .dot 输出,零依赖) | 数据流框架可用 trait 抽象 `Analysis` |
| Lab4 | `codegen/`(Layout、Munch、X64) | 汇编仍用字符串拼接(保持教学);必要时引入 `cfg` 特性 |
| Lab5 | `regalloc/`(Allocator、LinearScan、Frame、TempMap……) | 寄存器分配器自写;Java 版的 `runtime/runtime.c` **不移植**(见下方关于 runtime 的说明) |
| Lab6 | GC 运行时(Java 版是 `gc.c`/`gc.h`) | 同 Lab5,不移植 C 运行时 |
| Lab7 | `ssa/`(Translate、PhiElim、Ccp、ValueNumber、Cse……) | 建立在 Lab3 的数据流框架上 |

> 原则:每个 Lab 的 Rust 模块与 Java 版同名同构,但**不复制 Java 的类和继承体系**——例如 `util/set/` 的五个集合类在 Rust 里用标准库集合 + 少量 trait 即可;`util/Tuple`、`util/Plist`(链表)等在 Rust 里有更自然的表达(元组、`Vec`),到时按需取舍。

> **关于 runtime(已确认)**:Java 版 Lab5/6 的 C 运行时(runtime.c、gc.c)只是原课程仓库的入门测试用,本项目**不移植、不引入 `cc`/`build.rs` 编译进二进制**;后续需要时手写运行时(纯 Rust 或独立生成,届时再定)。

## 9. 待拍板决策点(已评审确认,结论见第 11 节)

| # | 问题 | 建议 | 备选 |
|---|------|------|------|
| D1 | **Lab1 是否补全所有占位**?(Java 版是练习骨架:lexer 只认 3 种 token、parser 大部分抛 Todo、Interpreter/MaxArgument 是空的) | 补全。既然是"改写"而非"照抄练习",应当交付一个能跑通全部 benchmark 解析、测试全绿的完整 Lab1;课程练习感通过后续 Lab 的 `todo!()` 保留 | 保留占位,交付与 Java 版等价的骨架,习题由你补 |
| D2 | **第三方库范围** | `clap`(CLI,derive)+ `log`/`env_logger`(日志)+ `thiserror`(错误派生);测试零依赖;不引入 tokio | — |
| D3 | **AST 是否提前到 Lab1 建立**(Java 版 Lab1 的 parser 不产 AST,Lab2 才建) | 提前建立。Rust 枚举建 AST 成本低,parser 因此可测试、可为后续 Lab 直接复用 | 严格跟随课程:Lab1 只做语法检查,Lab2 再建 ast 模块 |
| D4 | `benchmarks/` 迁移方式 | **复制**到根目录(两份并存;`tiger/` 留作 Java 参照,以后删) | 移动(mv),tiger 仓库内不再保留 |
| D5 | 仓库收尾 | 外层仓库首次提交时,把 `tiger/` 加进 `.gitignore` 或作为 submodule 处理,避免嵌套仓库混乱 | 直接把 tiger/ 内容并入外层仓库 |

## 10. 验收标准(Lab1 完成时)

- [x] `cargo build` 无警告;`cargo test` 全绿(26 个测试);
- [x] `tiger --dump token <file>` 输出与 Java 版同形状(Kind 名为变体名,见偏差 #5);
- [x] `benchmarks/` 全部 38 个 .java 文件 parse-only 通过(退出码 0;Monster.java 10 万行/2.4MB,release 下约 80ms);
- [x] 语法错误报告包含行列位置(优于 Java 版)。

## 11. 实施记录与偏差(Lab1 已完成)

决策确认:**D1 补全所有占位**(Lab1 全量实现,后续 Lab 的练习点用 `todo!()` 宏标记)、**D3 AST 提前到 Lab1 建立**、**D4 复制 benchmarks 到根目录**(两份并存)、**D5 `.gitignore` 忽略 `tiger/`**。

实施中对方案的小幅偏差(均属必要修正或澄清):

| # | 偏差 | 原因 |
|---|------|------|
| 1 | `Kind` 增加 `Else` | 设计文档 5.4 的 Kind 列表漏了 `else` 关键字(标准 MiniJava 文法必须有,`NestIf.java` 等 benchmark 依赖) |
| 2 | `Error::Compile` 的 `row`/`col` 由 `Option<u32>` 改为 `u32` | Java 版的 null 是 Lab1 待办(课程注释明确要求填真实行列号);全实现中错误必带位置,非空更简洁,`#[error(..)]` 模板与文档一致 |
| 3 | 命令行为 clap 双横线 `--dump token`(Java 版是 `-dump`) | clap 不支持多字符短选项;`-h/--help` 退出码 1 与 Java 版一致;`--dump` 非法取值由 `value_parser` 报错 |
| 4 | lexer 增加 `//` 行注释跳过 | 38 个 benchmark 中有 12 个带注释(TreeVisitor、Cha 等),Java 版 Lab1 骨架不支持注释、无法解析这些文件 |
| 5 | Kind 显示名直接用枚举变体名(`This`/`IntegerLit`/`Eof`),不再手写大写映射表 | Java 的 `Token.toString()` 用大写枚举名(如 `INTEGER_LITERAL`);Rust 派生 `Debug` 即输出变体名,零依赖、免维护(见 5.4) |
| 6 | Parser 增加 1 token 前瞻(`lookahead` 字段) | 方法体 `VarDecl* Statement*` 的经典歧义:类类型局部变量(`Tree root;`)与赋值语句(`root = ...;`)都以 id 开头,需看 id 后一个 token 区分(Java 骨架注释未体现) |
| 7 | 未引入 `stacker`/调栈 | Monster 系列是顺序语句,递归深度有限;实测 2.4MB/10 万行解析约 80ms,无爆栈风险 |
| 8 | **不设 `Error::Todo` 变体,练习点用 `todo!()`/`unimplemented!()`(panic)** | Java 的 `Todo` 是未捕获的 `AssertionError`,语义就是直接崩溃;panic 与之一致且消息自带精确位置。代价:退出码为 101(Java 为 1),测试断言"练习没做"改用 `#[should_panic]`/`catch_unwind` 而非 `matches!` |

性能基线:release 下 38 个 benchmark 合计约 1.2s;Monster.java(10 万行)单文件约 80ms。
