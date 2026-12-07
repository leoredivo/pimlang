use pimlang_parser;

mod compiler;
use crate::compiler::compile;

use std::path::{Path, PathBuf};
use std::process::{exit, Command};
use std::{env, fs};

const SETUP_DIR: &str = "emulated_setup";

fn main() {
    let path = env::args().nth(1).expect("usage: pimcompile <file.pim>");
    let src = fs::read_to_string(&path).unwrap_or_else(|e| panic!("Couldn't read {path}: {e}"));

    let prog = pimlang_parser::grammar::ProgramParser::new()
        .parse(&src)
        .unwrap_or_else(|e| {
            eprintln!("Parse error in {path}: {e}");
            exit(1);
        });

    let compiled_prog = compile(prog);

    // Put compiled_prog in emulated_setup and compile it to an executable
    let stem = Path::new(&path)
        .file_stem()
        .expect("input path has no file name");
    let setup_dir = PathBuf::from(SETUP_DIR);
    let out_path = setup_dir.join(stem).with_extension("c");
    let exe_path = setup_dir.join(stem).with_extension("out");

    fs::write(&out_path, compiled_prog)
        .unwrap_or_else(|e| panic!("Couldn't write {}: {e}", out_path.display()));

    let output = Command::new("gcc")
        .args(["-O3", "-g", "-march=native", "-Wall", "-Werror"])
        .arg(&out_path)
        .arg(setup_dir.join("pim_ops.c"))
        .arg("-o")
        .arg(&exe_path)
        .args(["-lnuma", "-lm"])
        .output()
        .expect("Failed to run gcc");

    if !output.status.success() {
        eprintln!("gcc failed compiling {}:", out_path.display());
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        exit(1);
    }

    println!("Built {}", exe_path.display());
}
