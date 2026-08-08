//! AST 打印(对应 Java 版 `ast/PrettyPrinter.java`)。
//!
//! 输出一棵缩进的语法树:每行一个节点,语句/声明缩进展开,
//! 表达式用带括号的源码风格内联打印。供测试断言与 Lab2 复用。

use crate::ast::*;

/// 打印整个程序,返回多行字符串(末尾无换行)。
pub fn pretty(program: &Program) -> String {
    let mut out = String::new();
    write_program(&mut out, program, 0);
    out
}

fn write_program(out: &mut String, program: &Program, level: usize) {
    match program {
        Program::Program(main, classes) => {
            line(out, level, "Program");
            write_main_class(out, main, level + 1);
            for class in classes {
                write_class_decl(out, class, level + 1);
            }
        }
    }
}

fn write_main_class(out: &mut String, main: &MainClass, level: usize) {
    line(
        out,
        level,
        &format!("MainClass {} (String[] {})", main.name, main.arg),
    );
    write_stm(out, &main.stm, level + 1);
}

fn write_class_decl(out: &mut String, class: &ClassDecl, level: usize) {
    match &class.parent {
        Some(parent) => line(
            out,
            level,
            &format!("ClassDecl {} extends {}", class.name, parent),
        ),
        None => line(out, level, &format!("ClassDecl {}", class.name)),
    }
    for var in &class.vars {
        write_var_decl(out, var, level + 1);
    }
    for method in &class.methods {
        write_method_decl(out, method, level + 1);
    }
}

fn write_var_decl(out: &mut String, var: &VarDecl, level: usize) {
    line(out, level, &format!("VarDecl: {} {}", var.ty, var.name));
}

fn write_method_decl(out: &mut String, method: &MethodDecl, level: usize) {
    let params = method
        .params
        .iter()
        .map(|(ty, name)| format!("{ty} {name}"))
        .collect::<Vec<_>>()
        .join(", ");
    line(
        out,
        level,
        &format!(
            "MethodDecl: public {} {} ({params})",
            method.ret, method.name
        ),
    );
    for var in &method.vars {
        write_var_decl(out, var, level + 1);
    }
    for stm in &method.stms {
        write_stm(out, stm, level + 1);
    }
    line(out, level + 1, &format!("Return: {}", write_exp(&method.ret_exp)));
}

fn write_stm(out: &mut String, stm: &Stm, level: usize) {
    match stm {
        Stm::Block(stms) => {
            line(out, level, "Stm: Block");
            for s in stms {
                write_stm(out, s, level + 1);
            }
        }
        Stm::If(cond, then_branch, else_branch) => {
            line(out, level, &format!("Stm: If ({})", write_exp(cond)));
            line(out, level + 1, "then:");
            write_stm(out, then_branch, level + 2);
            line(out, level + 1, "else:");
            write_stm(out, else_branch, level + 2);
        }
        Stm::While(cond, body) => {
            line(out, level, &format!("Stm: While ({})", write_exp(cond)));
            write_stm(out, body, level + 1);
        }
        Stm::Println(exp) => {
            line(out, level, &format!("Stm: Println ({})", write_exp(exp)))
        }
        Stm::Assign(name, exp) => line(
            out,
            level,
            &format!("Stm: Assign ({name}, {})", write_exp(exp)),
        ),
        Stm::AssignArray(name, index, exp) => line(
            out,
            level,
            &format!(
                "Stm: AssignArray ({name}, {}, {})",
                write_exp(index),
                write_exp(exp)
            ),
        ),
    }
}

/// 表达式内联打印:二元运算总是加括号,与优先级无关,输出确定。
fn write_exp(exp: &Exp) -> String {
    match exp {
        Exp::IntLit(n) => n.to_string(),
        Exp::True => "true".to_string(),
        Exp::False => "false".to_string(),
        Exp::Id(name) => name.clone(),
        Exp::This => "this".to_string(),
        Exp::NewArray(size) => format!("new int[{}]", write_exp(size)),
        Exp::NewObject(name) => format!("new {name}()"),
        Exp::Not(inner) => format!("!{}", write_exp(inner)),
        Exp::Op(left, op, right) => {
            format!("({} {op} {})", write_exp(left), write_exp(right))
        }
        Exp::Index(base, index) => {
            format!("{}[{}]", write_exp(base), write_exp(index))
        }
        Exp::Length(base) => format!("{}.length", write_exp(base)),
        Exp::Call(receiver, name, args) => {
            let args =
                args.iter().map(write_exp).collect::<Vec<_>>().join(", ");
            format!("{}.{name}({args})", write_exp(receiver))
        }
    }
}

fn line(out: &mut String, level: usize, text: &str) {
    for _ in 0..level {
        out.push_str("  ");
    }
    out.push_str(text);
    out.push('\n');
}
