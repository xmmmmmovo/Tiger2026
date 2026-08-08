//! MiniJava 抽象语法树(对应 Java 版 Lab2 的 `ast/Ast.java`,Lab1 提前建立)。
//!
//! 每个节点只记录结构;源码位置(Lab1)仅在 `MainClass` 上记录起始 `Span`,
//! 后续 Lab 再做全量 span 补齐(见 `docs/03-Rust改写设计方案.md` 第 8 节)。

pub mod pretty;

use std::fmt;

use crate::util::Span;

/// 标识符。后续 Lab 可以换成 intern 的符号表 id。
pub type Id = String;

/// 一个完整的 MiniJava 程序。
#[derive(Debug, Clone, PartialEq)]
pub enum Program {
    /// 主类 + 若干普通类
    Program(MainClass, Vec<ClassDecl>),
}

/// 主类:`class name { public static void main(String[] arg) { stm } }`
#[derive(Debug, Clone, PartialEq)]
pub struct MainClass {
    /// 类名
    pub name: Id,
    /// `main` 的参数名
    pub arg: Id,
    /// 方法体中的唯一语句
    pub stm: Stm,
    /// `class` 关键字的位置
    pub span: Span,
}

/// 普通类:`class name [extends parent] { vars methods }`
#[derive(Debug, Clone, PartialEq)]
pub struct ClassDecl {
    pub name: Id,
    /// `extends` 的父类名(没有则为 `None`)
    pub parent: Option<Id>,
    pub vars: Vec<VarDecl>,
    pub methods: Vec<MethodDecl>,
}

/// 变量声明:`Type id ;`
#[derive(Debug, Clone, PartialEq)]
pub struct VarDecl {
    pub ty: Type,
    pub name: Id,
}

/// 方法声明:`public Type name ( params ) { vars stms return exp ; }`
#[derive(Debug, Clone, PartialEq)]
pub struct MethodDecl {
    pub ret: Type,
    pub name: Id,
    /// 形参列表:(类型, 名字)
    pub params: Vec<(Type, Id)>,
    /// 局部变量声明
    pub vars: Vec<VarDecl>,
    /// 语句序列
    pub stms: Vec<Stm>,
    /// `return` 后的表达式
    pub ret_exp: Exp,
}

/// MiniJava 类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    /// `int []`
    IntArray,
    /// `boolean`
    Boolean,
    /// `int`
    Int,
    /// 类类型,名字为类名
    Class(Id),
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::IntArray => f.write_str("int[]"),
            Type::Boolean => f.write_str("boolean"),
            Type::Int => f.write_str("int"),
            Type::Class(name) => f.write_str(name),
        }
    }
}

/// 语句。
#[derive(Debug, Clone, PartialEq)]
pub enum Stm {
    /// `{ stms }`
    Block(Vec<Stm>),
    /// `if (exp) stm else stm`
    If(Exp, Box<Stm>, Box<Stm>),
    /// `while (exp) stm`
    While(Exp, Box<Stm>),
    /// `System.out.println(exp);`
    Println(Exp),
    /// `id = exp ;`
    Assign(Id, Exp),
    /// `id [ index ] = exp ;`
    AssignArray(Id, Exp, Exp),
}

/// 二元运算符,按优先级从低到高:
/// `&&` → `<` → `+`/`-` → `*`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    And,
    Lt,
    Add,
    Sub,
    Times,
}

impl fmt::Display for BinOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            BinOp::And => "&&",
            BinOp::Lt => "<",
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Times => "*",
        })
    }
}

/// 表达式。
#[derive(Debug, Clone, PartialEq)]
pub enum Exp {
    /// 整数字面量
    IntLit(i32),
    /// `true`
    True,
    /// `false`
    False,
    /// 标识符
    Id(Id),
    /// `this`
    This,
    /// `new int [ exp ]`
    NewArray(Box<Exp>),
    /// `new id ()`
    NewObject(Id),
    /// `! exp`
    Not(Box<Exp>),
    /// 二元运算
    Op(Box<Exp>, BinOp, Box<Exp>),
    /// `exp [ exp ]`
    Index(Box<Exp>, Box<Exp>),
    /// `exp . length`
    Length(Box<Exp>),
    /// `exp . id ( args )`
    Call(Box<Exp>, Id, Vec<Exp>),
}
