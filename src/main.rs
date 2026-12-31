use crate::{checker::Checker, parser::Parser};

mod ast;
mod checker;
mod lexer;
mod parser;
mod span;
mod symbol;
mod typed;

fn main() {
    let src = r#"
        fn main(): int = {
            x := 1
            x + 1
        }

        # fn a(x: int): int = if x > 2 { 3 } else { 21 }

        "#
    .to_string();
    let mut parser = Parser::new(src);
    match parser.parse() {
        Ok(items) => {
            let mut checker = Checker::new(parser.into_interner());
            match checker.typed(items) {
                Ok(_) => {}
                Err(e) => {
                    eprintln!("{:?}", e.msg)
                }
            }
        }
        Err(e) => {
            eprintln!("{:?}", e.msg)
        }
    }
}
