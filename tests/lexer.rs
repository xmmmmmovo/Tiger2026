//! 词法分析集成测试:token 种类、lexeme、行列号、`-dump` 输出格式、报错。

use tiger::lexer::{Kind, Lexer, Token};
use tiger::util::Error;

/// 把源码全部词法化成 token 列表(含 EOF)。词法错误直接 panic。
fn lex(src: &str) -> Vec<Token> {
    let mut lexer = Lexer::new(src);
    let mut out = Vec::new();
    loop {
        let t = lexer.next_token().expect("lex error");
        let done = t.kind == Kind::Eof;
        out.push(t);
        if done {
            break;
        }
    }
    out
}

/// 只取 token 种类序列。
fn kinds(src: &str) -> Vec<Kind> {
    lex(src).into_iter().map(|t| t.kind).collect()
}

#[test]
fn all_keywords() {
    assert_eq!(
        kinds(
            "boolean class else extends false if int length main new \
             public return static String System this true void while out println"
        ),
        vec![
            Kind::Boolean,
            Kind::Class,
            Kind::Else,
            Kind::Extends,
            Kind::False,
            Kind::If,
            Kind::Int,
            Kind::Length,
            Kind::Main,
            Kind::New,
            Kind::Public,
            Kind::Return,
            Kind::Static,
            Kind::String,
            Kind::System,
            Kind::This,
            Kind::True,
            Kind::Void,
            Kind::While,
            Kind::Out,
            Kind::Println,
            Kind::Eof,
        ]
    );
}

#[test]
fn keywords_have_no_lexeme() {
    let toks = lex("class");
    assert_eq!(toks[0].kind, Kind::Class);
    assert_eq!(toks[0].lexeme, None);
}

#[test]
fn identifiers_keep_lexeme() {
    let toks = lex("foo bar123 _x y_2");
    let kinds: Vec<_> = toks.iter().map(|t| t.kind).collect();
    assert_eq!(kinds, vec![Kind::Id, Kind::Id, Kind::Id, Kind::Id, Kind::Eof]);
    let names: Vec<_> =
        toks[..4].iter().map(|t| t.lexeme.clone().unwrap()).collect();
    assert_eq!(names, vec!["foo", "bar123", "_x", "y_2"]);
}

#[test]
fn integer_literals_keep_text() {
    let toks = lex("0 42 100000000");
    let kinds: Vec<_> = toks.iter().map(|t| t.kind).collect();
    assert_eq!(
        kinds,
        vec![Kind::IntegerLit, Kind::IntegerLit, Kind::IntegerLit, Kind::Eof]
    );
    let texts: Vec<_> =
        toks[..3].iter().map(|t| t.lexeme.clone().unwrap()).collect();
    assert_eq!(texts, vec!["0", "42", "100000000"]);
}

#[test]
fn all_symbols() {
    assert_eq!(
        kinds("+ - * < = ! && ( ) { } [ ] ; , ."),
        vec![
            Kind::Add,
            Kind::Minus,
            Kind::Times,
            Kind::Lt,
            Kind::Assign,
            Kind::Not,
            Kind::And,
            Kind::Lparen,
            Kind::Rparen,
            Kind::Lbrace,
            Kind::Rbrace,
            Kind::Lbracket,
            Kind::Rbracket,
            Kind::Semicolon,
            Kind::Comma,
            Kind::Dot,
            Kind::Eof,
        ]
    );
}

#[test]
fn system_out_println_is_three_tokens() {
    assert_eq!(
        kinds("System.out.println(x);"),
        vec![
            Kind::System,
            Kind::Dot,
            Kind::Out,
            Kind::Dot,
            Kind::Println,
            Kind::Lparen,
            Kind::Id,
            Kind::Rparen,
            Kind::Semicolon,
            Kind::Eof,
        ]
    );
}

#[test]
fn line_comments_are_skipped() {
    assert_eq!(kinds("// a whole line comment\nx"), vec![Kind::Id, Kind::Eof]);
    // 行尾注释:注释直到行尾,下一行继续
    let toks = lex("x // trailing\ny");
    let ids: Vec<_> = toks.iter().filter(|t| t.kind == Kind::Id).collect();
    assert_eq!(ids.len(), 2);
    assert_eq!(ids[0].row, 1);
    assert_eq!(ids[1].row, 2);
    // 纯注释文件:只剩 EOF
    assert_eq!(kinds("// nothing else"), vec![Kind::Eof]);
}

#[test]
fn positions_are_one_based() {
    let toks = lex("a");
    assert_eq!((toks[0].row, toks[0].col), (1, 1)); // Id a
    assert_eq!((toks[1].row, toks[1].col), (1, 2)); // Eof

    let toks = lex("a\nb");
    assert_eq!((toks[0].row, toks[0].col), (1, 1));
    assert_eq!((toks[1].row, toks[1].col), (2, 1));
    assert_eq!((toks[2].row, toks[2].col), (2, 2)); // Eof

    let toks = lex("  x");
    assert_eq!((toks[0].row, toks[0].col), (1, 3));

    let toks = lex("\n\n  x");
    assert_eq!((toks[0].row, toks[0].col), (3, 3));

    // Windows 换行 \r\n:行号照常推进
    let toks = lex("\r\nx");
    assert_eq!((toks[0].row, toks[0].col), (2, 1));
}

#[test]
fn eof_token_has_position() {
    let toks = lex("");
    assert_eq!((toks[0].kind, toks[0].row, toks[0].col), (Kind::Eof, 1, 1));

    let toks = lex("ab");
    assert_eq!((toks[1].kind, toks[1].row, toks[1].col), (Kind::Eof, 1, 3));
}

#[test]
fn token_display_format() {
    let toks = lex("foo 42");
    // KIND: <lexeme|NONE>: at row R: at column C(KIND 为枚举变体名)
    assert_eq!(toks[0].to_string(), "Id: foo: at row 1: at column 1");
    assert_eq!(toks[1].to_string(), "IntegerLit: 42: at row 1: at column 5");

    let toks = lex("class");
    assert_eq!(toks[0].to_string(), "Class: <NONE>: at row 1: at column 1");

    let toks = lex("x");
    assert_eq!(toks[1].to_string(), "Eof: <NONE>: at row 1: at column 2");
}

#[test]
fn single_ampersand_is_an_error() {
    let mut lexer = Lexer::new("&");
    let err = lexer.next_token().unwrap_err();
    match err {
        Error::Compile { msg, row, col } => {
            assert!(msg.contains("unexpected character"), "msg = {msg}");
            assert_eq!((row, col), (1, 1));
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn unknown_character_is_an_error() {
    let mut lexer = Lexer::new("x @ y");
    assert_eq!(lexer.next_token().unwrap().kind, Kind::Id);
    let err = lexer.next_token().unwrap_err();
    match err {
        Error::Compile { msg, row, col } => {
            assert!(msg.contains("unexpected character"), "msg = {msg}");
            assert_eq!((row, col), (1, 3));
        }
        other => panic!("unexpected error: {other:?}"),
    }
}
