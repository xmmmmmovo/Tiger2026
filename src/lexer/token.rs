//! Token 与 Kind(对应 Java 版 `lexer/Token.java`)。
//!
//! Java 版 Lab1 骨架只列了 14 种 Kind(且是练习点);这里按标准 MiniJava
//! 文法补全全部 token,并额外把 `System`/`out`/`println` 作为专用关键字
//! (这样 `System.out.println(exp);` 就是 `SYSTEM DOT OUT DOT PRINTLN LPAREN exp
//! RPAREN SEMICOLON` 六个 token,文法与 Java 版 Parser 注释一致)。

use std::fmt;

/// token 种类,按"关键字 / 符号 / 其他"分组。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    // ---- 关键字 ----
    Boolean,
    Class,
    Else,
    Extends,
    False,
    If,
    Int,
    Length,
    Main,
    New,
    Public,
    Return,
    Static,
    String,
    System,
    This,
    True,
    Void,
    While,
    /// `System.out.println` 中的 `out`(专用关键字,不是普通标识符)
    Out,
    /// `System.out.println` 中的 `println`(专用关键字,不是普通标识符)
    Println,

    // ---- 符号 ----
    /// `=`
    Assign,
    /// `+`
    Add,
    /// `&&`
    And,
    /// `,`
    Comma,
    /// `.`
    Dot,
    /// `{`
    Lbrace,
    /// `[`
    Lbracket,
    /// `(`
    Lparen,
    /// `<`
    Lt,
    /// `-`
    Minus,
    /// `!`
    Not,
    /// `}`
    Rbrace,
    /// `]`
    Rbracket,
    /// `)`
    Rparen,
    /// `;`
    Semicolon,
    /// `*`
    Times,

    // ---- 其他 ----
    /// 标识符,lexeme 为名字
    Id,
    /// 整数字面量,lexeme 为数字文本
    IntegerLit,
    /// 文件结束
    Eof,
}

impl Kind {
    /// 关键字查表:把标识符文本映射为关键字 Kind。
    /// 大小写敏感(MiniJava 只有 `String`/`System` 大写开头)。
    pub fn from_keyword(s: &str) -> Option<Kind> {
        Some(match s {
            "boolean" => Kind::Boolean,
            "class" => Kind::Class,
            "else" => Kind::Else,
            "extends" => Kind::Extends,
            "false" => Kind::False,
            "if" => Kind::If,
            "int" => Kind::Int,
            "length" => Kind::Length,
            "main" => Kind::Main,
            "new" => Kind::New,
            "public" => Kind::Public,
            "return" => Kind::Return,
            "static" => Kind::Static,
            "String" => Kind::String,
            "System" => Kind::System,
            "this" => Kind::This,
            "true" => Kind::True,
            "void" => Kind::Void,
            "while" => Kind::While,
            "out" => Kind::Out,
            "println" => Kind::Println,
            _ => return None,
        })
    }
}

impl fmt::Display for Kind {
    /// 直接输出枚举变体名(如 `Kind::This` → "This"),
    /// 由派生的 `Debug` 提供,无需手写映射表。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

/// 一个 token:种类 + 可选 lexeme + 1-based 行列位置。
///
/// 与 Java 版不同:位置不允许为 null(EOF 也带真实位置——文件结束处)。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    /// ID 名 / 整数字面量文本;其余 token 为 `None`
    pub lexeme: Option<String>,
    /// 行号,从 1 开始
    pub row: u32,
    /// 列号,从 1 开始
    pub col: u32,
}

impl fmt::Display for Token {
    /// 与 Java 版 `Token.toString()` 同形状的格式:
    /// `KIND: <lexeme|NONE>: at row R: at column C`
    /// (KIND 为枚举变体名,如 `Class`/`Id`,与 Java 的大写风格不同)。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {}: at row {}: at column {}",
            self.kind,
            self.lexeme.as_deref().unwrap_or("<NONE>"),
            self.row,
            self.col
        )
    }
}
