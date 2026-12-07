use pimlang_parser;

mod compiler;
use crate::compiler::compile;

use std::{env, fs};

fn main() {
    let path = env::args().nth(1).expect("usage: <file.pim>");
    let src = fs::read_to_string(&path).expect("Couldn't read file");

    let prog = pimlang_parser::grammar::ProgramParser::new()
        .parse(&src)
        .unwrap();

    let compiled_prog = compile(prog);

    println!("{}", compiled_prog);
}
