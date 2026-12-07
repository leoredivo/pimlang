fn main() {
    // Generate a parser from every .lalrpop file under parser/
    lalrpop::Configuration::new()
        .set_in_dir("parser")
        .emit_rerun_directives(true)
        .process()
        .unwrap();
}
