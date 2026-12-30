use crate::parser::Parser;

mod ast;
mod lexer;
mod parser;
mod span;
mod symbol;
mod typed;

fn main() {
    let src = r#"

        fn add(a: int, b: int): int = a - b

        fn a(x: int): int = add(x, 2)

        "#
    .to_string();
    let mut parser = Parser::new(src);
    match parser.parse() {
        Ok(items) => {
            println!("{:#?}", items)
        }
        Err(e) => {
            println!("{:?}", e.msg)
        }
    }
}
