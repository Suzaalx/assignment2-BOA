// Boa compiler: variables and binary operators
// CSCI 282L - Week 2

use sexp::{Atom, Sexp};
use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{Read, Write};

// ============== AST ==============

#[derive(Debug, Clone)]
enum Expr {
    Num(i32),
    Var(String),
    Let(Vec<(String, Expr)>, Box<Expr>),
    UnOp(UnOp, Box<Expr>),
    BinOp(BinOp, Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone)]
enum UnOp {
    Add1,
    Sub1,
    Negate,
}

#[derive(Debug, Clone)]
enum BinOp {
    Plus,
    Minus,
    Times,
}

// ============== Parser ==============

fn parse_expr(s: &Sexp) -> Expr {
    match s {
        Sexp::Atom(Atom::I(n)) => Expr::Num(i32::try_from(*n).unwrap()),

        Sexp::Atom(Atom::S(name)) => {
            if name == "let" || name == "add1" || name == "sub1" || name == "negate" {
                panic!("Invalid use of keyword as identifier: {}", name);
            }
            Expr::Var(name.clone())
        }

        Sexp::Atom(Atom::F(_)) => panic!("Floats not supported"),

        Sexp::List(vec) => match &vec[..] {
            [Sexp::Atom(Atom::S(op)), Sexp::List(bindings), body] if op == "let" => {
                let parsed_bindings: Vec<(String, Expr)> = bindings
                    .iter()
                    .map(|binding| match binding {
                        Sexp::List(pair) => match &pair[..] {
                            [Sexp::Atom(Atom::S(name)), expr] => {
                                (name.clone(), parse_expr(expr))
                            }
                            _ => panic!("Invalid binding: {:?}", pair),
                        },
                        _ => panic!("Invalid binding: {:?}", binding),
                    })
                    .collect();
                Expr::Let(parsed_bindings, Box::new(parse_expr(body)))
            }

            [Sexp::Atom(Atom::S(op)), e] if op == "add1" => {
                Expr::UnOp(UnOp::Add1, Box::new(parse_expr(e)))
            }
            [Sexp::Atom(Atom::S(op)), e] if op == "sub1" => {
                Expr::UnOp(UnOp::Sub1, Box::new(parse_expr(e)))
            }
            [Sexp::Atom(Atom::S(op)), e] if op == "negate" => {
                Expr::UnOp(UnOp::Negate, Box::new(parse_expr(e)))
            }

            [Sexp::Atom(Atom::S(op)), e1, e2] if op == "+" => Expr::BinOp(
                BinOp::Plus,
                Box::new(parse_expr(e1)),
                Box::new(parse_expr(e2)),
            ),
            [Sexp::Atom(Atom::S(op)), e1, e2] if op == "-" => Expr::BinOp(
                BinOp::Minus,
                Box::new(parse_expr(e1)),
                Box::new(parse_expr(e2)),
            ),
            [Sexp::Atom(Atom::S(op)), e1, e2] if op == "*" => Expr::BinOp(
                BinOp::Times,
                Box::new(parse_expr(e1)),
                Box::new(parse_expr(e2)),
            ),

            _ => panic!("Invalid expression: {:?}", vec),
        },
    }
}

// ============== Code generation ==============

fn compile_expr(e: &Expr, env: &HashMap<String, i32>, stack_offset: i32) -> String {
    match e {
        Expr::Num(n) => format!("mov rax, {}", n),

        Expr::Var(name) => match env.get(name) {
            Some(offset) => format!("mov rax, [rsp - {}]", offset),
            None => panic!("Unbound variable: {}", name),
        },

        Expr::Let(bindings, body) => {
            let mut instrs = Vec::new();
            let mut new_env = env.clone();
            let mut current_offset = stack_offset;

            for (name, expr) in bindings.iter() {
                if bindings.iter().filter(|(n, _)| n == name).count() > 1 {
                    panic!("Duplicate binding: {}", name);
                }

                instrs.push(compile_expr(expr, &new_env, current_offset));
                instrs.push(format!("mov [rsp - {}], rax", current_offset));
                new_env.insert(name.clone(), current_offset);
                current_offset += 8;
            }

            instrs.push(compile_expr(body, &new_env, current_offset));
            instrs.join("\n  ")
        }

        Expr::UnOp(op, expr) => {
            let expr_instrs = compile_expr(expr, env, stack_offset);
            let op_instr = match op {
                UnOp::Add1 => "add rax, 1",
                UnOp::Sub1 => "sub rax, 1",
                UnOp::Negate => "imul rax, -1",
            };
            format!("{}\n  {}", expr_instrs, op_instr)
        }

        Expr::BinOp(op, e1, e2) => {
            let mut instrs = Vec::new();

            instrs.push(compile_expr(e1, env, stack_offset));
            instrs.push(format!("mov [rsp - {}], rax", stack_offset));
            instrs.push(compile_expr(e2, env, stack_offset + 8));

            match op {
                BinOp::Plus => {
                    instrs.push(format!("add rax, [rsp - {}]", stack_offset));
                }
                BinOp::Minus => {
                    instrs.push(format!("mov rbx, [rsp - {}]", stack_offset));
                    instrs.push("sub rbx, rax".to_string());
                    instrs.push("mov rax, rbx".to_string());
                }
                BinOp::Times => {
                    instrs.push(format!("imul rax, [rsp - {}]", stack_offset));
                }
            }

            instrs.join("\n  ")
        }
    }
}

// ============== Main ==============

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <input.snek> <output.s>", args[0]);
        std::process::exit(1);
    }

    let in_name = &args[1];
    let out_name = &args[2];

    let mut in_file = File::open(in_name)?;
    let mut in_contents = String::new();
    in_file.read_to_string(&mut in_contents)?;

    let sexp = sexp::parse(&in_contents).unwrap();
    let expr = parse_expr(&sexp);

    let env = HashMap::new();
    let instrs = compile_expr(&expr, &env, 8);

    let asm_program = format!(
        "section .text
global our_code_starts_here
our_code_starts_here:
  {}
  ret
",
        instrs
    );

    let mut out_file = File::create(out_name)?;
    out_file.write_all(asm_program.as_bytes())?;

    Ok(())
}
