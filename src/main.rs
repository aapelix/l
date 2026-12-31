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

        fn a(x: int): int = if x > 2 add(x, 2) else if x > 2 1 else 5

        fn main() = {
            mut b := 2
            b = add(b, 5)
        }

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
