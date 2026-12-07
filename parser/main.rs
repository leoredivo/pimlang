use pimlang_parser;
use std::{env, fs};

fn main() {
    let path = env::args().nth(1).expect("usage: <file.pim>");
    let src = fs::read_to_string(&path).expect("Couldn't read file");

    let prog = pimlang_parser::grammar::ProgramParser::new()
        .parse(&src)
        .unwrap();
}
