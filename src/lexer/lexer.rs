//! 词法分析器(对应 Java 版 `lexer/Lexer.java`)。
//!
//! 一次性把源文件读成 `Vec<char>` 后逐字符扫描,维护 `pos` 游标与
//! 1-based 的 `row`/`col`。Java 版的空白跳过、行列号由调用方操心等问题,
//! 这里全部收敛到本实现内。
//!
//! 除标准 MiniJava token 外,还跳过 `//` 行注释——benchmark 里有 12 个文件
//! 带注释(Java 版 Lab1 骨架不支持,需要学生自行补充)。

use crate::control;
use crate::lexer::token::{Kind, Token};
use crate::util::{Error, Result};

/// 词法分析器。
#[derive(Debug)]
pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
    row: u32,
    col: u32,
}

impl Lexer {
    /// 从源码字符串创建分析器,位置从 (1, 1) 开始。
    pub fn new(source: &str) -> Self {
        Lexer { chars: source.chars().collect(), pos: 0, row: 1, col: 1 }
    }

    /// 返回下一个 token;到达输入末尾时返回 `Kind::Eof`(带真实位置)。
    pub fn next_token(&mut self) -> Result<Token> {
        let token = self.next_token0()?;
        if control::Control::get().dump_token {
            println!("{token}");
        }
        Ok(token)
    }

    // ---- 内部实现 ----

    fn next_token0(&mut self) -> Result<Token> {
        self.skip_trivia();
        let row = self.row;
        let col = self.col;

        let Some(c) = self.peek() else {
            // 文件结束:位置为最后一个字符之后
            return Ok(Token { kind: Kind::Eof, lexeme: None, row, col });
        };

        let kind = match c {
            // 单字符符号
            '+' => {
                self.bump();
                Kind::Add
            }
            '-' => {
                self.bump();
                Kind::Minus
            }
            '*' => {
                self.bump();
                Kind::Times
            }
            '<' => {
                self.bump();
                Kind::Lt
            }
            '=' => {
                self.bump();
                Kind::Assign
            }
            '!' => {
                self.bump();
                Kind::Not
            }
            '(' => {
                self.bump();
                Kind::Lparen
            }
            ')' => {
                self.bump();
                Kind::Rparen
            }
            '{' => {
                self.bump();
                Kind::Lbrace
            }
            '}' => {
                self.bump();
                Kind::Rbrace
            }
            '[' => {
                self.bump();
                Kind::Lbracket
            }
            ']' => {
                self.bump();
                Kind::Rbracket
            }
            ';' => {
                self.bump();
                Kind::Semicolon
            }
            ',' => {
                self.bump();
                Kind::Comma
            }
            '.' => {
                self.bump();
                Kind::Dot
            }
            // 双字符符号:&&
            '&' => {
                self.bump();
                if self.peek() == Some('&') {
                    self.bump();
                    Kind::And
                } else {
                    return Err(Error::Compile {
                        msg: "unexpected character: '&'".to_string(),
                        row,
                        col,
                    });
                }
            }
            // 数字:整数字面量
            c if c.is_ascii_digit() => {
                let start = self.pos;
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.bump();
                }
                let text: String = self.chars[start..self.pos].iter().collect();
                return Ok(Token {
                    kind: Kind::IntegerLit,
                    lexeme: Some(text),
                    row,
                    col,
                });
            }
            // 标识符与关键字
            c if is_id_start(c) => {
                let start = self.pos;
                while self.peek().is_some_and(is_id_char) {
                    self.bump();
                }
                let text: String = self.chars[start..self.pos].iter().collect();
                return match Kind::from_keyword(&text) {
                    Some(kind) => Ok(Token { kind, lexeme: None, row, col }),
                    None => Ok(Token {
                        kind: Kind::Id,
                        lexeme: Some(text),
                        row,
                        col,
                    }),
                };
            }
            _ => {
                return Err(Error::Compile {
                    msg: format!("unexpected character: '{c}'"),
                    row,
                    col,
                });
            }
        };

        Ok(Token { kind, lexeme: None, row, col })
    }

    /// 跳过空白与 `//` 行注释,同步维护 row/col。
    fn skip_trivia(&mut self) {
        loop {
            match self.peek() {
                Some(' ') | Some('\t') | Some('\r') | Some('\n') => {
                    self.bump();
                }
                Some('/') if self.peek2() == Some('/') => {
                    // 行注释:跳到行尾(含换行符)
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.bump();
                    }
                }
                _ => return,
            }
        }
    }

    /// 当前字符(不推进)。
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    /// 当前位置的后一个字符(不推进)。
    fn peek2(&self) -> Option<char> {
        self.chars.get(self.pos + 1).copied()
    }

    /// 消费当前字符并推进位置(`\n` 时 row+1、col 归 1)。
    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.row += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }
}

/// 标识符首字符:字母或下划线。
fn is_id_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

/// 标识符后续字符:字母、数字或下划线。
fn is_id_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}
