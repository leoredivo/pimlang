use interpreter::{Expr, Expr::Literal, PimLang, Value, Variable, VariableStore};
// pub enum Literal {

// }
// use crate::interpreter::{self, Expr::{BoolLiteral, FloatLiteral,IntLiteral}, PimLang::SetVar};

// use crate::interpreter::Expr;
// use crate::interpreter::Expr::BoolLiteral;
// use crate::interpreter::PimLang;
// use crate::interpreter::Variable;
// use crate::interpreter::VariableStore;

fn main() {
    let mut interpreter = VariableStore::new();

    let prog = PimLang::Sequence(
        Box::new(PimLang::Sequence(
            Box::new(PimLang::SetVar(
                Variable("a".to_string()),
                Expr::Literal(Value::Int(2)), // Expr::Ceiling(Box::new(Expr::FloatLiteral(4.5))),
            )),
            Box::new(PimLang::SetVar(
                Variable("b".to_string()),
                Expr::Add(
                    Box::new(Expr::Literal(Value::Int(3))),
                    Box::new(Expr::Literal(Value::Float(0.14))),
                ),
            )),
        )),
        Box::new(PimLang::While(
            Literal(Value::Bool(true)),
            Box::new(PimLang::Output(Variable("a".to_string()))),
        )),
    );
    interpreter.interpret(&prog);
    // let prog2 = interpreter.interpret(&prog);
}
