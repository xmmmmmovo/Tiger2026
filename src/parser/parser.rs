//! 递归下降解析器(对应 Java 版 `parser/Parser.java`)。
//!
//! 与 Java 版的两点不同:
//! 1. 每个产生式返回 AST 节点(Java 版 Lab1 只吃 token 不建树);
//! 2. 语法错误统一返回 [`Error::Compile`] 并带行列位置(Java 版只打印后
//!    `System.exit(1)`,不定位)。
//!
//! 表达式优先级链(标准 MiniJava 文法,修正了 Java 版注释里的笔误):
//! `Exp → AndExp(&& 循环) → LtExp(< 循环) → AddSubExp(+ - 循环) →
//! TimesExp(* 循环) → NotExp(! 前缀 + 后缀链) → AtomExp(原子)`

use std::fs;
use std::path::Path;

use log::debug;

use crate::ast::*;
use crate::lexer::{Kind, Lexer, Token};
use crate::util::{Error, Result, Span};

/// 打开文件并解析出完整的 MiniJava 程序(对外总入口)。
///
/// 对应 Java 版 `Tiger.main` → `new Parser(fileName).parse()` 的完整流程:
/// 读文件(`Error::Io` 包装)→ 建 Lexer → 递归下降解析。
pub fn parse_file(path: &Path) -> Result<Program> {
    let source = fs::read_to_string(path)?;
    debug!("parsing {} ({} bytes)", path.display(), source.len());
    let mut lexer = Lexer::new(&source);
    let mut parser = Parser::new(&mut lexer);
    parser.parse_program()
}

/// 递归下降解析器。持有 Lexer 的可变借用、当前 token 与一个前瞻 token。
pub struct Parser<'a> {
    lexer: &'a mut Lexer,
    current: Token,
    /// 前瞻 token,用于区分方法体内的变量声明与赋值语句
    /// (`Tree root;` vs `root = ...;`)
    lookahead: Token,
}

impl<'a> Parser<'a> {
    /// 创建一个解析器;前两个 token 由 [`Parser::parse_program`] 内部读取。
    pub fn new(lexer: &'a mut Lexer) -> Self {
        Parser {
            lexer,
            current: Token { kind: Kind::Eof, lexeme: None, row: 0, col: 0 },
            lookahead: Token { kind: Kind::Eof, lexeme: None, row: 0, col: 0 },
        }
    }

    // ///////////////////////////////////////////////////////////
    // 连接 lexer 与 parser 的工具方法

    /// 取下一个 token 作为当前 token(lookahead 被新 token 顶替)。
    fn advance(&mut self) -> Result<()> {
        self.current =
            std::mem::replace(&mut self.lookahead, self.lexer.next_token()?);
        Ok(())
    }

    /// 断言当前 token 是指定种类;是则前进,否则报带位置的语法错误。
    fn eat_token(&mut self, kind: Kind) -> Result<()> {
        if self.current.kind == kind {
            return self.advance();
        }
        Err(self.unexpected(&kind.to_string()))
    }

    /// 断言当前 token 是标识符,返回其名字;否则报语法错误。
    fn expect_id(&mut self) -> Result<Id> {
        if self.current.kind == Kind::Id {
            let name = self.current.lexeme.clone().unwrap_or_default();
            self.advance()?;
            Ok(name)
        } else {
            Err(self.unexpected(&Kind::Id.to_string()))
        }
    }

    /// 构造"期望 X,实际得到 Y"的错误,位置取当前 token。
    fn unexpected(&self, expected: &str) -> Error {
        Error::Compile {
            msg: format!("Expects: {expected}, but got: {}", self.current.kind),
            row: self.current.row,
            col: self.current.col,
        }
    }

    // ///////////////////////////////////////////////////////////
    // 语法产生式

    /// `Program -> MainClass ClassDecl*`
    pub fn parse_program(&mut self) -> Result<Program> {
        self.current = self.lexer.next_token()?;
        self.lookahead = self.lexer.next_token()?;
        let main = self.parse_main_class()?;
        let classes = self.parse_class_decls()?;
        self.eat_token(Kind::Eof)?;
        Ok(Program::Program(main, classes))
    }

    /// `MainClass -> class id { public static void main ( String [] id ) { Statement } }`
    fn parse_main_class(&mut self) -> Result<MainClass> {
        let span = Span::new(self.current.row, self.current.col);
        self.eat_token(Kind::Class)?;
        let name = self.expect_id()?;
        self.eat_token(Kind::Lbrace)?;
        self.eat_token(Kind::Public)?;
        self.eat_token(Kind::Static)?;
        self.eat_token(Kind::Void)?;
        self.eat_token(Kind::Main)?;
        self.eat_token(Kind::Lparen)?;
        self.eat_token(Kind::String)?;
        self.eat_token(Kind::Lbracket)?;
        self.eat_token(Kind::Rbracket)?;
        let arg = self.expect_id()?;
        self.eat_token(Kind::Rparen)?;
        self.eat_token(Kind::Lbrace)?;
        let stm = self.parse_statement()?;
        self.eat_token(Kind::Rbrace)?;
        self.eat_token(Kind::Rbrace)?;
        Ok(MainClass { name, arg, stm, span })
    }

    /// `ClassDecls -> ClassDecl ClassDecls | ε`
    fn parse_class_decls(&mut self) -> Result<Vec<ClassDecl>> {
        let mut decls = Vec::new();
        while self.current.kind == Kind::Class {
            decls.push(self.parse_class_decl()?);
        }
        Ok(decls)
    }

    /// `ClassDecl -> class id [extends id] { VarDecl* MethodDecl* }`
    fn parse_class_decl(&mut self) -> Result<ClassDecl> {
        self.eat_token(Kind::Class)?;
        let name = self.expect_id()?;
        let parent = if self.current.kind == Kind::Extends {
            self.advance()?;
            Some(self.expect_id()?)
        } else {
            None
        };
        self.eat_token(Kind::Lbrace)?;
        let vars = self.parse_var_decls()?;
        let methods = self.parse_method_decls()?;
        self.eat_token(Kind::Rbrace)?;
        Ok(ClassDecl { name, parent, vars, methods })
    }

    /// `VarDecls -> VarDecl VarDecls | ε`
    ///
    /// 变量声明以 `Type` 开头。方法体内 `VarDecl* Statement*` 有歧义:
    /// 类类型变量声明(`Tree root;`)与赋值语句(`root = ...;`)都以 id 开头,
    /// 用 1 token 前瞻区分:id 后仍是 id 才是变量声明,后跟 `=`/`[` 是赋值语句。
    fn parse_var_decls(&mut self) -> Result<Vec<VarDecl>> {
        let mut vars = Vec::new();
        while self.starts_var_decl() {
            vars.push(self.parse_var_decl()?);
        }
        Ok(vars)
    }

    /// 当前 token 是否开始一个变量声明。
    fn starts_var_decl(&self) -> bool {
        match self.current.kind {
            // `int`/`boolean` 只可能是类型,一定是变量声明
            Kind::Int | Kind::Boolean => true,
            // 类类型:需要再跟一个 id(变量名)才是声明;`=`/`[` 则是赋值语句
            Kind::Id => self.lookahead.kind == Kind::Id,
            _ => false,
        }
    }

    /// `VarDecl -> Type id ;`
    fn parse_var_decl(&mut self) -> Result<VarDecl> {
        let ty = self.parse_type()?;
        let name = self.expect_id()?;
        self.eat_token(Kind::Semicolon)?;
        Ok(VarDecl { ty, name })
    }

    /// `Type -> int [] | boolean | int | id`
    fn parse_type(&mut self) -> Result<Type> {
        match self.current.kind {
            Kind::Int => {
                self.advance()?;
                if self.current.kind == Kind::Lbracket {
                    self.advance()?;
                    self.eat_token(Kind::Rbracket)?;
                    Ok(Type::IntArray)
                } else {
                    Ok(Type::Int)
                }
            }
            Kind::Boolean => {
                self.advance()?;
                Ok(Type::Boolean)
            }
            Kind::Id => Ok(Type::Class(self.expect_id()?)),
            _ => Err(self.unexpected("a type")),
        }
    }

    /// `MethodDecls -> MethodDecl MethodDecls | ε`
    fn parse_method_decls(&mut self) -> Result<Vec<MethodDecl>> {
        let mut methods = Vec::new();
        while self.current.kind == Kind::Public {
            methods.push(self.parse_method()?);
        }
        Ok(methods)
    }

    /// `Method -> public Type id ( FormalList ) { VarDecl* Statement* return Exp ; }`
    fn parse_method(&mut self) -> Result<MethodDecl> {
        self.eat_token(Kind::Public)?;
        let ret = self.parse_type()?;
        let name = self.expect_id()?;
        self.eat_token(Kind::Lparen)?;
        let params = self.parse_formal_list()?;
        self.eat_token(Kind::Rparen)?;
        self.eat_token(Kind::Lbrace)?;
        let vars = self.parse_var_decls()?;
        let stms = self.parse_statements()?;
        self.eat_token(Kind::Return)?;
        let ret_exp = self.parse_exp()?;
        self.eat_token(Kind::Semicolon)?;
        self.eat_token(Kind::Rbrace)?;
        Ok(MethodDecl { ret, name, params, vars, stms, ret_exp })
    }

    /// `FormalList -> Type id FormalRest* | ε`
    /// `FormalRest -> , Type id`
    fn parse_formal_list(&mut self) -> Result<Vec<(Type, Id)>> {
        let mut params = Vec::new();
        if self.current.kind == Kind::Rparen {
            return Ok(params);
        }
        loop {
            let ty = self.parse_type()?;
            let name = self.expect_id()?;
            params.push((ty, name));
            if self.current.kind == Kind::Comma {
                self.advance()?;
            } else {
                break;
            }
        }
        Ok(params)
    }

    /// `Statements -> Statement Statements | ε`
    ///
    /// 语句以 `{` `if` `while` `System` `id` 开头;遇到 `return` 或 `}` 即停止。
    fn parse_statements(&mut self) -> Result<Vec<Stm>> {
        let mut stms = Vec::new();
        while matches!(
            self.current.kind,
            Kind::Lbrace | Kind::If | Kind::While | Kind::System | Kind::Id
        ) {
            stms.push(self.parse_statement()?);
        }
        Ok(stms)
    }

    /// `Statement -> { Statement* } | if ( Exp ) Statement else Statement |
    /// while ( Exp ) Statement | System.out.println ( Exp ) ; |
    /// id = Exp ; | id [ Exp ] = Exp ;`
    fn parse_statement(&mut self) -> Result<Stm> {
        match self.current.kind {
            Kind::Lbrace => {
                self.advance()?;
                let stms = self.parse_statements()?;
                self.eat_token(Kind::Rbrace)?;
                Ok(Stm::Block(stms))
            }
            Kind::If => {
                self.advance()?;
                self.eat_token(Kind::Lparen)?;
                let cond = self.parse_exp()?;
                self.eat_token(Kind::Rparen)?;
                let then_branch = Box::new(self.parse_statement()?);
                self.eat_token(Kind::Else)?;
                let else_branch = Box::new(self.parse_statement()?);
                Ok(Stm::If(cond, then_branch, else_branch))
            }
            Kind::While => {
                self.advance()?;
                self.eat_token(Kind::Lparen)?;
                let cond = self.parse_exp()?;
                self.eat_token(Kind::Rparen)?;
                let body = Box::new(self.parse_statement()?);
                Ok(Stm::While(cond, body))
            }
            Kind::System => {
                self.advance()?;
                self.eat_token(Kind::Dot)?;
                self.eat_token(Kind::Out)?;
                self.eat_token(Kind::Dot)?;
                self.eat_token(Kind::Println)?;
                self.eat_token(Kind::Lparen)?;
                let exp = self.parse_exp()?;
                self.eat_token(Kind::Rparen)?;
                self.eat_token(Kind::Semicolon)?;
                Ok(Stm::Println(exp))
            }
            Kind::Id => {
                let name = self.expect_id()?;
                if self.current.kind == Kind::Lbracket {
                    // 数组元素赋值
                    self.advance()?;
                    let index = self.parse_exp()?;
                    self.eat_token(Kind::Rbracket)?;
                    self.eat_token(Kind::Assign)?;
                    let value = self.parse_exp()?;
                    self.eat_token(Kind::Semicolon)?;
                    Ok(Stm::AssignArray(name, index, value))
                } else {
                    self.eat_token(Kind::Assign)?;
                    let value = self.parse_exp()?;
                    self.eat_token(Kind::Semicolon)?;
                    Ok(Stm::Assign(name, value))
                }
            }
            _ => Err(self.unexpected("a statement")),
        }
    }

    // ///////////////////////////////////////////////////////////
    // 表达式(优先级从低到高)

    /// `Exp -> AndExp (&& AndExp)*`
    fn parse_exp(&mut self) -> Result<Exp> {
        let mut left = self.parse_and_exp()?;
        while self.current.kind == Kind::And {
            self.advance()?;
            let right = self.parse_and_exp()?;
            left = Exp::Op(Box::new(left), BinOp::And, Box::new(right));
        }
        Ok(left)
    }

    /// `AndExp -> LtExp (< LtExp)*`
    fn parse_and_exp(&mut self) -> Result<Exp> {
        let mut left = self.parse_lt_exp()?;
        while self.current.kind == Kind::Lt {
            self.advance()?;
            let right = self.parse_lt_exp()?;
            left = Exp::Op(Box::new(left), BinOp::Lt, Box::new(right));
        }
        Ok(left)
    }

    /// `LtExp -> AddSubExp ((+|-) AddSubExp)*`
    fn parse_lt_exp(&mut self) -> Result<Exp> {
        let mut left = self.parse_add_sub_exp()?;
        loop {
            let op = match self.current.kind {
                Kind::Add => BinOp::Add,
                Kind::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance()?;
            let right = self.parse_add_sub_exp()?;
            left = Exp::Op(Box::new(left), op, Box::new(right));
        }
        Ok(left)
    }

    /// `AddSubExp -> TimesExp (* TimesExp)*`
    fn parse_add_sub_exp(&mut self) -> Result<Exp> {
        let mut left = self.parse_times_exp()?;
        while self.current.kind == Kind::Times {
            self.advance()?;
            let right = self.parse_times_exp()?;
            left = Exp::Op(Box::new(left), BinOp::Times, Box::new(right));
        }
        Ok(left)
    }

    /// `TimesExp -> NotExp`
    fn parse_times_exp(&mut self) -> Result<Exp> {
        self.parse_not_exp()
    }

    /// `NotExp -> ! NotExp | AtomExp ( .length | .id ( ExpList ) | [ Exp ] )*`
    fn parse_not_exp(&mut self) -> Result<Exp> {
        if self.current.kind == Kind::Not {
            self.advance()?;
            let exp = self.parse_not_exp()?;
            return Ok(Exp::Not(Box::new(exp)));
        }

        let mut exp = self.parse_atom_exp()?;
        // 后缀链:[exp] / .length / .id(args)
        loop {
            match self.current.kind {
                Kind::Dot => {
                    self.advance()?;
                    if self.current.kind == Kind::Length {
                        self.advance()?;
                        exp = Exp::Length(Box::new(exp));
                    } else {
                        let name = self.expect_id()?;
                        self.eat_token(Kind::Lparen)?;
                        let args = self.parse_exp_list()?;
                        self.eat_token(Kind::Rparen)?;
                        exp = Exp::Call(Box::new(exp), name, args);
                    }
                }
                Kind::Lbracket => {
                    self.advance()?;
                    let index = self.parse_exp()?;
                    self.eat_token(Kind::Rbracket)?;
                    exp = Exp::Index(Box::new(exp), Box::new(index));
                }
                _ => break,
            }
        }
        Ok(exp)
    }

    /// `AtomExp -> ( Exp ) | INTEGER_LITERAL | true | false | this | id |
    /// new int [ Exp ] | new id ( )`
    fn parse_atom_exp(&mut self) -> Result<Exp> {
        let row = self.current.row;
        let col = self.current.col;
        match self.current.kind {
            Kind::Lparen => {
                self.advance()?;
                let exp = self.parse_exp()?;
                self.eat_token(Kind::Rparen)?;
                Ok(exp)
            }
            Kind::IntegerLit => {
                let text = self.current.lexeme.clone().unwrap_or_default();
                self.advance()?;
                let value: i32 = text.parse().map_err(|_| Error::Compile {
                    msg: format!("integer literal out of range: {text}"),
                    row,
                    col,
                })?;
                Ok(Exp::IntLit(value))
            }
            Kind::True => {
                self.advance()?;
                Ok(Exp::True)
            }
            Kind::False => {
                self.advance()?;
                Ok(Exp::False)
            }
            Kind::This => {
                self.advance()?;
                Ok(Exp::This)
            }
            Kind::Id => Ok(Exp::Id(self.expect_id()?)),
            Kind::New => {
                self.advance()?;
                match self.current.kind {
                    Kind::Int => {
                        self.advance()?;
                        self.eat_token(Kind::Lbracket)?;
                        let size = self.parse_exp()?;
                        self.eat_token(Kind::Rbracket)?;
                        Ok(Exp::NewArray(Box::new(size)))
                    }
                    Kind::Id => {
                        let name = self.expect_id()?;
                        self.eat_token(Kind::Lparen)?;
                        self.eat_token(Kind::Rparen)?;
                        Ok(Exp::NewObject(name))
                    }
                    _ => {
                        Err(self.unexpected("int or an identifier after 'new'"))
                    }
                }
            }
            _ => Err(self.unexpected("an expression")),
        }
    }

    /// `ExpList -> Exp (, Exp)* | ε`
    fn parse_exp_list(&mut self) -> Result<Vec<Exp>> {
        let mut exps = Vec::new();
        if self.current.kind == Kind::Rparen {
            return Ok(exps);
        }
        exps.push(self.parse_exp()?);
        while self.current.kind == Kind::Comma {
            self.advance()?;
            exps.push(self.parse_exp()?);
        }
        Ok(exps)
    }
}
