# 02 Java 源码逐文件分析

> 本文件对 `tiger/` 下每个目录、每个文件的**用途、关键类型与方法、依赖关系、当前状态与注意事项**做逐一分析。
> 阅读顺序建议:构建文件 → 入口 → control → lexer → parser → slp → util → test → benchmark。

---

## 1. 构建与仓库文件

### 1.1 `tiger/README`
- **用途**:项目说明文件。
- **状态**:空文件,无任何内容。

### 1.2 `tiger/settings.gradle`
- **用途**:Gradle 设置。
- **内容**:`rootProject.name = 'tiger'`,并 `include 'test'`。
- **注意**:`include 'test'` 把 test 目录当 Gradle 子项目,与 `build.gradle` 里同时定义 test sourceSet 的做法重复,属于小冗余,不影响实际使用。

### 1.3 `tiger/build.gradle`
- **用途**:构建脚本。
- **内容**:
  - `java` 插件;`group = 'sse.ustc'`、`version = '1.0'`(产出 jar 名 `tiger-1.0.jar`);
  - 主源码目录 `src/`,测试源码目录 `test/`;
  - 依赖:`junit-jupiter:5.10.0` + `junit-platform-launcher:1.10.0`,`useJUnitPlatform()`。

### 1.4 `.git`(嵌套仓库)
- `lab1` 为当前分支(本地),远程 `origin` 上有 `lab1`~`lab7` 七个分支,后续 Lab 均基于前一个分支 merge(见 01 文档第 4 节)。

---

## 2. 入口:`src/Tiger.java`

- **用途**:编译器主入口。
- **流程**:
  1. `new CommandLine().scan(args)` 解析命令行,得到待编译文件名(无文件名则静默返回);
  2. `new Parser(fileName)` 创建解析器;
  3. `parser.parse()` 完成语法分析(当前只做语法检查,不产出 AST)。
- **注意**:异常声明为 `throws Exception`,实际错误处理散落在各处(如 `System.exit(1)`)。

---

## 3. `src/control/`(命令行与控制标志)

### 3.1 `CommandLine.java`
- **用途**:表驱动的命令行参数解析框架。后续每个 Lab 只需在参数表里加一行。
- **关键结构**:
  - `enum Kind { Bool, Empty, Int, String, StringList }` —— 参数取值类型;
  - `record Arg(String name, String option, String description, Kind kind, Consumer<Object> action)` —— 参数表项;
  - `scan(String[] args)` —— 解析逻辑:
    - 不以 `-` 开头的参数视为**输入文件名**(只允许一个,重复报错);
    - 以 `-` 开头者去掉 `-` 后与参数表匹配,按 `Kind` 消费后续参数(`Empty` 不消费),并把值交给 `action`;
    - 未匹配 → `error("invalid option: ...")`。
  - `error(msg)` 打印 `Error: ...` + usage 后 `System.exit(1)`;`usage()` 打印版权信息(SSE USTC,2013-)与选项列表,`output()` 负责按列对齐。
- **当前注册的参数**:
  - `-dump {token}`:置 `Control.Lexer.dumpToken = true`(词法分析时逐 token 打印);
  - `-help`:打印 usage 后退出(退出码 1)。
- **小问题**:`Kind.Bool` 的解析在 Java 里写成了两段重复的 switch(第一次空跑 action,第二次才传值),逻辑冗余但结果正确;`StringList` 参数用 `,` 分隔。

### 3.2 `Control.java`
- **用途**:全局控制标志的命名空间(静态字段,进程内全局可变)。
- **内容**:`public static class Lexer { public static boolean dumpToken = false; }`
- **Rust 改写要点**:静态可变状态在 Rust 里要换成 `static OnceLock<Control>` + 原子量/只读结构,或显式传递。

---

## 4. `src/lexer/`(词法分析)

### 4.1 `Token.java`
- **用途**:Token 模型。
- **关键结构**:
  - `enum Kind`(按字母序排列,共 13 种):`ADD CLASS COMMA DOT EOF ID INT LBRACKET LENGTH LPAREN NEW RBRACKET RPAREN SEMICOLON`;
  - `Kind kind` + `Optional<String> lexeme`(附加词素,如 ID 的名字、INT 的字面量)+ `Integer rowNum/colNum`(可空);
  - 两个构造器(带/不带 lexeme);`toString()` 输出 `KIND: <lexeme|NONE>: at row R: at column C`。
- **状态**:**不完整**。MiniJava 的全部 token 远不止 13 种——注释里写明这是 Lab1 习题 8("fill in other possible tokens")。缺的关键字有 `boolean class extends false if int length main new public return static String System this true void while println out`,缺的符号有 `= == < > + - * && ! ( ) { } [ ] , ; .` 中的大部分。
- **注意**:`rowNum/colNum` 允许为 null(EOF 处、未实现处都是 null),与 "row 1-based/col 1-based" 的常规约定需要自己把握。

### 4.2 `Lexer.java`
- **用途**:词法分析器。
- **结构**:`record Lexer(String fileName, InputStream fileStream)`,逐字节从流中读。
- **`nextToken0()`**(已实现部分):
  1. 读一个字节,跳过 `' '`、`'\t'`、`'\n'`;
  2. `-1`(流尾)→ 返回 `EOF`;`'+'` → `ADD`;`','` → `COMMA`;
  3. **其余一律 `throw new Todo(c)`**(Lab1 习题 9,注释提示"全部代码应少于 50 行"——提示用查表/状态机的方式而不是逐个 if)。
- **`nextToken()`**:调用 `nextToken0()`,任何异常(包括 Todo)→ `System.exit(1)`;若 `dumpToken` 为 true 则打印该 token。
- **状态**:仅能识别 3 种 token;**行列号全部为 null**,注释要求自己设计 `rowNum/colNum` 的更新方式。
- **注意**:空白只跳 `' '`/`'\t'`/`'\n'`,**不支持 `//` 行注释**——但 `benchmark/` 38 个文件里有 12 个带注释(TreeVisitor、Cha 等),课程解法需自行补充注释跳过,Rust 版已实现(见 03 文档 11 节偏差 #4)。

---

## 5. `src/parser/`(语法分析)

### 5.1 `Parser.java`
- **用途**:MiniJava 的递归下降语法分析器(当前只做语法检查,不建 AST)。
- **字段**:`inputFileName`、`BufferedInputStream inputStream`、`Lexer lexer`、`Token current`。
- **工具方法**:
  - `advance()`:取下一个 token;
  - `eatToken(kind)`:校验当前 token 类型,不匹配则打印 `Expects: ...` / `But got: ...` 并 `error("syntax error")`;
  - `error(msg)`:打印后 `System.exit(1)`;
  - `initParser()`/`finalizeParser()`:打开/关闭文件流;`parse()` 串起 `initParser → parseProgram → finalizeParser`,返回 null。
- **文法与各产生式实现状态**(方法注释里写的就是文法;注意部分注释有笔误,如 `TimesExp` 注释写成了 `! TimesExp`、`AddSubExp` 注释写成了 `*`,实际按标准 MiniJava 文法:优先级从低到高为 `&& < < +- * ! 后缀`):

| 方法 | 文法 | 状态 |
|------|------|------|
| `parseExpList` | `ExpList → Exp (, Exp)*` | ✅ 已实现 |
| `parseAtomExp` | `(exp) \| int \| true \| false \| this \| id \| new int[exp] \| new id()` | ✅ 已实现 |
| `parseNotExp` | `AtomExp (.id(exps) \| [exp] \| .length)*`(后缀链) | ✅ 已实现 |
| `parseTimesExp` | `!` 前缀 + `NotExp` | ❌ `throw new Todo()` |
| `parseAddSubExp` | `+ -` 二元运算链 | ❌ `Todo` |
| `parseLtExp` | `<` 二元运算链 | ❌ `Todo` |
| `parseAndExp` | `&&` 二元运算链 | ❌ `Todo` |
| `parseExp` | 表达式总入口 | ❌ `Todo` |
| `parseStatement` | `{stm*} \| if(exp) stm else stm \| while(exp) stm \| System.out.println(exp); \| id = exp; \| id[exp] = exp;` | ❌ `Todo` |
| `parseStatements` | `Statement*` | ❌ `Todo` |
| `parseType` | `int[] \| boolean \| int \| id` | ❌ `Todo` |
| `parseVarDecl` | `Type id ;`(内部调 `parseType`) | ✅ 已实现 |
| `parseVarDecls` | `VarDecl*` | ❌ `Todo` |
| `parseFormalList` | `Type id (, Type id)*` | ❌ `Todo` |
| `parseMethod` | `public Type id (FormalList) { VarDecl* Statement* return Exp ; }` | ❌ `Todo` |
| `parseMethodDecls` | `MethodDecl*` | ❌ `Todo` |
| `parseClassDecl` | `class id { ... }` / `class id extends id { ... }`(只吃了 `class id`,其余 Todo) | ⚠️ 部分 |
| `parseClassDecls` | `ClassDecl*`(循环直到不是 CLASS) | ✅ 已实现 |
| `parseMainClass` | `class id { public static void main(String[] id) { Statement } }`(Lab1 习题 11) | ❌ `Todo` |
| `parseProgram` | `MainClass ClassDecl* EOF` | ✅ 已实现 |

- **注意**:
  1. 表达式优先级链的实现模式很清晰:每个优先级一层方法,循环处理同优先级运算符,形成 `Exp → AndExp(&&) → LtExp(<) → AddSubExp(+ -) → TimesExp(*)/NotExp(!) → NotExp(后缀链) → AtomExp(原子)` 的调用链,其中 `!` 应放在 `NotExp` 层处理(标准 MiniJava 中 `!` 与后缀 `.length` 同层,Java 注释里把它写进了 TimesExp 层,是笔误);
  2. 错误处理全部是"打印 + 退出",没有 token 位置信息,定位困难;
  3. 不做任何语义检查,也不产出 AST(那是 Lab2 的事)。

---

## 6. `src/slp/`(SLP 迷你语言)

> SLP = Straight-Line Program,来自 Appel《现代编译原理》第 1 章,是"无分支、无循环"的语句语言,用于热身。它是**自包含**的:AST + 解释器 + 编译器,与主管线解耦。
> **注:该部分为用户此前已实现的入门热身练习,Rust 改写方案中已删除(见 03 文档),本分析仅作 Java 仓库的参照保留。**

### 6.1 `Slp.java`
- **用途**:SLP 的抽象语法树(用嵌套 sealed interface + record 表达)。
- **结构**:
  - `Exp.T`(表达式):`Eseq(stm, exp)`(先执行语句再求值表达式)、`Id(name)`、`Op(left, op, right)`、`Num(n)`;
  - `Stm.T`(语句):`Assign(id, exp)`、`Compound(s1, s2)`(顺序执行)、`Print(List<Exp>)`。
- 对应书中的 `CompoundStm/AssignStm/PrintStm/IdExp/NumExp/OpExp/EseqExp`。

### 6.2 `PrettyPrint.java`
- **用途**:把 AST 打印成可读文本。
- **行为**:
  - `Num → "5"`,`Id → x`,`Op → "left op right"`,`Eseq → "(stm, exp)"`;
  - `Compound → "s1;\ns2"`,`Assign → "x = exp"`,`Print → "print(e1, e2, )"`。
- **注意**:Print 的实现在每个表达式后都打印 `", "`,会多出一个尾逗号(教学框架的小瑕疵,测试没校验它的精确输出)。

### 6.3 `MaxArgument.java`
- **用途**:Appel 教材习题 1.1 —— 计算语句树中 `Print` 的参数个数的**最大值**(递归遍历整棵树)。
- **状态**:`maxExp`/`maxStm` 全部 `throw new Todo(...)`,待补。
- **测试预期**:对 `sample1`,`maxStm == 2`。

### 6.4 `Interpreter.java`
- **用途**:SLP 解释器。
- **结构**:`HashMap<String, Integer> memory`(变量 → 值);`interpExp(exp) -> int`、`interpStm(stm)`。
- **状态**:全部 `throw new Todo(...)`,待补。
- **测试预期**:`sample1` 解释执行后输出 `"8 7\n80\n"`。
- **注意**:`TestSlp.java` 调用了 `interpStm(prog, builder::append)` 这个带输出回调的重载,但当前 `Interpreter.java` 里**没有**这个方法——说明测试是按"Lab1 完整答案"编写的,与骨架不匹配(当前骨架下 `gradle test` 编译不过)。Rust 改写时按测试语义实现:解释器的输出可以写入一个可配置的 writer。

### 6.5 `Compiler.java`
- **用途**:把 SLP 编译成 **x64 AT&T 汇编**,再调用系统 `gcc` 链接成可执行文件(不经过 Tiger 的后续 Lab 管线,是独立的简易后端)。
- **流程**:
  1. `compileExp`:
     - `Id` → `movq x, %rax`;`Num` → `movq $n, %rax`;
     - `Op` → 先编译左子树,`pushq %rax` 压栈,编译右子树,`popq %rdx`,再按 op 发射 `addq %rdx, %rax` / `imulq %rdx`(其他 op 抛 Todo);
     - `Eseq` → 先编译语句,再编译表达式。
  2. `compileStm0`:
     - `Compound` → 顺序编译;`Assign` → 记录 id 到 `ids` 集合、编译表达式、`movq %rax, id`;
     - `Print` → 对每个表达式:编译后发射 `movq %rax, %rsi; movq $slp_format, %rdi; callq printf`,最后打印换行。
  3. `compileStm`(总入口):重置 `ids`/`buf` → 编译 → 写文件 `slp_gen.s`(`.data` 段:`slp_format: .string "%d "`、`new_line: .string "\n"`、每个变量 `.long 0`;`.text` 段:`main:` 先 `pushq %rbp / movq %rsp, %rbp`,末尾 `leave / ret`)→ `gcc -no-pie slp_gen.s` → 默认删除中间汇编文件(`keepAsm` 为 false 时)。
- **注意**:
  1. 依赖系统有 `gcc`(Windows 上需要 WSL 或 MSYS/MinGW 环境);
  2. `ids` 是 `HashSet`,变量声明顺序不确定(对单条汇编的正确性无影响);
  3. `gcc` 用 `Runtime.exec` 调用,没有任何输出捕获和错误处理。

### 6.6 `Main.java`
- **用途**:SLP 演示入口:对 `sample1`、`sample2` 依次执行 4 个 pass——PrettyPrint → MaxArgument(打印最大值)→ Interpreter → Compiler(x64)。
- **注意**:`sample2` 当前是 null(习题 3 要求自己写一个样例),运行 `slp.Main` 会在 MaxArgument 处抛 NPE——这也是"答案版"才能跑通的证据。

### 6.7 `SamplePrograms.java`
- **用途**:SLP 示例程序。
- `sample1`(教材经典程序):
  ```
  a := 5 + 3;
  b := (print(a, a - 1), 10 * a);
  print(b);
  ```
  即 `Compound(Assign(a, 5+3), Compound(Assign(b, Eseq(Print(a, a-1), 10*a)), Print(b)))`。
- `sample2`:null(习题 3,待补)。

---

## 7. `src/util/`(公共工具)

### 7.1 `Error.java`
- **用途**:编译器错误异常。继承 `AssertionError`,构造时在 stdout 打印红色下划线(`\033[31;4m`)的 `Compiler error`,然后作为异常向上抛(通常导致 JVM 退出)。
- **本质**:没有结构化信息(错误消息、位置)的"致命错误"标记,只是用颜色提示"这里出了问题"。

### 7.2 `Todo.java`
- **用途**:课程练习占位符。继承 `AssertionError`,打印红色 `TODO: please add your code here:`。
- **本质**:框架里所有"等你来补"的位置都 `throw new Todo(...)`。**它是课程评分机制**:程序一旦走到未完成的练习,立刻崩溃并明确提示。Rust 改写中直接对应 `todo!()` 宏(同样 panic、同样语义,消息自带位置),不设专用错误变体(见 03 文档 11 节偏差 #8)。

---

## 8. 测试:`test/slptest/TestSlp.java`

- **用途**:SLP 部分的 JUnit 5 单元测试。
- **内容**:
  | 测试 | 断言 | 与骨架的关系 |
  |------|------|--------------|
  | `testMaxArgs` | `maxStm(sample1) == 2` | 需要补全 MaxArgument |
  | `testPrint` | 打印 sample1(无断言,肉眼核对) | PrettyPrint 已完整 |
  | `testInterpreter` | 输出 `"8 7\n80\n"` | 需要补全 Interpreter,**且需要带输出回调的 `interpStm(prog, Consumer)` 重载**(骨架没有) |
  | `testCompiler` | `compile(prog1)` 返回字符串 `"8 7\n80\n"` | 被注释禁用(注释说明"不在 x64 上运行");引用了骨架中不存在的 `compile()` 方法,按"答案版"编写 |
- **结论**:测试文件是按 Lab1 **完整答案**写的,当前骨架编译不过。Rust 改写应把"测试期望"作为验收标准:maxArgs=2、解释器输出 `"8 7\n80\n"`。

---

## 9. `benchmark/`(MiniJava 测试程序集)

### 9.1 程序清单(45 个,共约 4.5 MB)

按用途大致分组:

| 分组 | 文件 |
|------|------|
| 经典算法 | `Factorial` `Fibonacci` `Fibonacci2` `Sum` `SumRec` `SquareSum` `BubbleSort` `QuickSort` `BinarySearch` `LinearSearch` `BinaryTree` `TreeVisitor` `LinkedList` `ArrayMax` `ArraySum` `LongLoop` `LeapYear` `EvenCheck` `PrimCheck` `TestEvenOdd` |
| 语言特性 | `Inherit`(继承)、`BoolOps`(布尔)、`ThisKeyword`(this)、`MethodCall`(方法调用)、`ObjectField`(对象字段)、`ExpressionOrder`(求值顺序)、`NestIf`(嵌套 if)、`Cha`(语法糖场景) |
| 优化相关(供 Lab3/7 回归) | `ConstFold`(常量折叠)、`DeadCode` `DeadClass` `DeadClass2`(死代码)、`AlgSimp`(代数化简) |
| 压力测试 | `Monster`(100,015 行,2.4 MB 单方法)、`Monster10`(25 行)、`Monster1000`(1,015 行)、`Monster10000`(10,015 行)、`Monster10w`(100,015 行,1.9 MB) |

- **Monster 系列**是同一个 `class Foo { public int foo() { ... } }` 的巨型单方法,用来考验编译器的**递归下降栈深度、长代码串处理、编译时间/内存**。
- 语言特性统计:`new int[]` 数组 6 个、`extends` 继承 5 个、`.length` 3 个、`&&` 5 个、`!` 6 个、`while` 39 处。

### 9.2 `test_all.py`(回归测试驱动)

- **原理**:以 `javac/java` 的输出为**黄金标准**,对比 Tiger 编译产物的运行输出:
  1. 遍历所有 `.java` 文件,先用 `java <file>`(JDK 11+ 单文件运行模式)跑出期望输出;
  2. 调用 `java -cp tiger-1.0.jar Tiger <file> -codegen x64 -alloc linear -trace ssa.inline -o <out>` 编译(注意这些选项来自**后续 Lab**,Lab1 的 CommandLine 根本不认识);
  3. 运行生成的二进制,与 Java 输出 diff;
  4. 汇总:`total / OK / compile failed / run failed / result wrong` 五类计数,并列出失败文件清单。
- **注意**:
  1. `raw_file.removeprefix("./")` 之后直接 `java <file>`,依赖 JDK 11+ 的单文件运行能力;
  2. 多线程框架(threading)实际被注释成串行执行;
  3. 有个小 bug:`test_one_case` 里 `tiger_out_file` 在拼进编译命令之后才转绝对路径(对最终结果无影响);
  4. 未来 Rust 版要复用这套逻辑,只需把第 2 步的编译命令换成 Rust 二进制。
