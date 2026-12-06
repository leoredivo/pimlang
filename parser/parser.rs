// TODO:
// dynamic memory allocation
// for loops

use lalrpop_util::lalrpop_mod;

pub mod ast;

lalrpop_mod!(pub grammar); // loads the parser generated from grammar.lalrpop

#[cfg(test)]
mod tests {
    use super::ast::*;
    use super::grammar;

    #[test]
    fn precedence() {
        // 1 + 2 * 3  should parse as  1 + (2 * 3)
        let e = grammar::ExprParser::new().parse("1 + 2 * 3").unwrap();
        assert_eq!(
            *e,
            Expr::BinOp(
                Box::new(Expr::Number(1)),
                BinOp::Add,
                Box::new(Expr::BinOp(
                    Box::new(Expr::Number(2)),
                    BinOp::Mul,
                    Box::new(Expr::Number(3)),
                )),
            )
        );
    }

    #[test]
    fn program() {
        let src = "x = Input(); while (x < 10) { x = x + 1; } print(x);";
        let prog = grammar::ProgramParser::new().parse(src).unwrap();
        assert_eq!(prog.len(), 3);
        assert_eq!(prog[2], Stmt::Output(Expr::Var("x".to_string())));
    }

    #[test]
    fn decls() {
        let src = "int *arr1[] = {1, 2, 3, 4, 5}; int x = 5; int **p = arr1; arr1[0] = 7;";
        let prog = grammar::ProgramParser::new().parse(src).unwrap();
        assert_eq!(prog.len(), 4);
    }
}
