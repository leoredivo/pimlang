// use self::Expr::{BoolLiteral, FloatLiteral, IntLiteral};
// use self::PimLang::SetVar;

// can't implement Copy
#[derive(Clone, Debug, PartialEq)]

pub enum Value {
    Float(f32),
    Bool(bool),
    Int(isize),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    FloatLiteral(f32),
    BoolLiteral(bool),
    IntLiteral(isize),
    Var(Variable),
    Add(Box<Expr>, Box<Expr>),
    Subtract(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    Divide(Box<Expr>, Box<Expr>),
    Less(Box<Expr>, Box<Expr>),
    Equal(Box<Expr>, Box<Expr>),
    Floor(Box<Expr>),
    Ceiling(Box<Expr>),
    Modulo(Box<Expr>, Box<Expr>),
    Abs(Box<Expr>),
}

// use std::ops::Add;
// impl Add for Expr {
//     type Output = Self;
//     fn add (self, rhs: Expr) -> Expr {

//     }
// }
impl Expr {
    fn evaluate_expr(&self, vars: &VariableStore) -> Value {
        match self {
            Expr::FloatLiteral(v) => Value::Float(*v),
            Expr::BoolLiteral(v) => Value::Bool(*v),
            Expr::IntLiteral(v) => Value::Int(*v),
            Expr::Var(v) => vars.0.get(v).unwrap().clone(),
            Expr::Add(v1, v2) => {
                let lhs = v1.evaluate_expr(vars);
                let rhs = v2.evaluate_expr(vars);

                if let Value::Float(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Float(a + b)
                    } else if let Value::Int(b) = rhs {
                        Value::Float(a + (b as f32))
                    } else {
                        panic!("Tried to add non-number!")
                    }
                } else if let Value::Int(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Float((a as f32) + b)
                    } else if let Value::Int(b) = rhs {
                        Value::Int(a + b)
                    } else {
                        panic!("Tried to add non-number!")
                    }
                } else {
                    panic!("Tried to add non-number!")
                }
            }
            Expr::Subtract(v1, v2) => {
                let lhs = v1.evaluate_expr(vars); //v1.evaluate_expr(vars);
                let rhs = v2.evaluate_expr(vars); //v2.evaluate_expr(vars);

                if let Value::Float(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Float(a - b)
                    } else if let Value::Int(b) = rhs {
                        Value::Float(a - (b as f32))
                    } else {
                        panic!("Tried to subtract non-number!")
                    }
                } else if let Value::Int(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Float((a as f32) - b)
                    } else if let Value::Int(b) = rhs {
                        Value::Int(a - b)
                    } else {
                        panic!("Tried to subtract non-number!")
                    }
                } else {
                    panic!("Tried to subtract non-number!")
                }
            }
            Expr::Multiply(v1, v2) => {
                let lhs = v1.evaluate_expr(vars);
                let rhs = v2.evaluate_expr(vars);

                if let Value::Float(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Float(a * b)
                    } else if let Value::Int(b) = rhs {
                        Value::Float(a * (b as f32))
                    } else {
                        panic!("Tried to multiply non-number!")
                    }
                } else if let Value::Int(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Float((a as f32) * b)
                    } else if let Value::Int(b) = rhs {
                        Value::Int(a * b)
                    } else {
                        panic!("Tried to multiply non-number!")
                    }
                } else {
                    panic!("Tried to multiply non-number!")
                }
            }
            Expr::Divide(v1, v2) => {
                let lhs = v1.evaluate_expr(vars);
                let rhs = v2.evaluate_expr(vars);

                if let Value::Float(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Float(a / b)
                    } else if let Value::Int(b) = rhs {
                        Value::Float(a / (b as f32))
                    } else {
                        panic!("Tried to divide non-number!")
                    }
                } else if let Value::Int(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Float((a as f32) / b)
                    } else if let Value::Int(b) = rhs {
                        Value::Int(a / b)
                    } else {
                        panic!("Tried to divide non-number!")
                    }
                } else {
                    panic!("Tried to divide non-number!")
                }
            }
            Expr::Less(v1, v2) => {
                let lhs = v1.evaluate_expr(vars);
                let rhs = v2.evaluate_expr(vars);

                if let Value::Float(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Bool(a < b)
                    } else if let Value::Int(b) = rhs {
                        Value::Bool(a < (b as f32))
                    }
                    // bools get promoted to floats when compared in C
                    else if let Value::Bool(b) = rhs {
                        Value::Bool(a < b as isize as f32)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else if let Value::Int(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Bool((a as f32) < b)
                    } else if let Value::Int(b) = rhs {
                        Value::Bool(a < b)
                    } else if let Value::Bool(b) = rhs {
                        Value::Bool(a < b as isize)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else if let Value::Bool(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Bool(((a as isize) as f32) < b)
                    } else if let Value::Int(b) = rhs {
                        Value::Bool((a as isize) < b)
                    } else if let Value::Bool(b) = rhs {
                        Value::Bool(a < b)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else {
                    panic!("Tried to compare non-number!")
                }
            }
            Expr::Equal(v1, v2) => {
                let lhs = v1.evaluate_expr(vars);
                let rhs = v2.evaluate_expr(vars);

                if let Value::Float(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Bool(a == b)
                    } else if let Value::Int(b) = rhs {
                        Value::Bool(a == (b as f32))
                    } else if let Value::Bool(b) = rhs {
                        Value::Bool(a == b as isize as f32)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else if let Value::Int(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Bool((a as f32) == b)
                    } else if let Value::Int(b) = rhs {
                        Value::Bool(a == b)
                    } else if let Value::Bool(b) = rhs {
                        Value::Bool(a == b as isize)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else if let Value::Bool(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Bool(((a as isize) as f32) == b)
                    } else if let Value::Int(b) = rhs {
                        Value::Bool((a as isize) == b)
                    } else if let Value::Bool(b) = rhs {
                        Value::Bool(a == b)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else {
                    panic!("Tried to compare non-number!")
                }
            }
            Expr::Floor(v) => {
                let rhs = v.evaluate_expr(vars);
                if let Value::Float(a) = rhs {
                    Value::Float(a.floor())
                } else {
                    panic!("Tried to floor a non-float!")
                }
            }
            Expr::Ceiling(v) => {
                let rhs = v.evaluate_expr(vars);
                if let Value::Float(a) = rhs {
                    Value::Float(a.ceil())
                } else {
                    panic!("Tried to ceil a non-float!")
                }
            }
            Expr::Modulo(v1, v2) => {
                let lhs = v1.evaluate_expr(vars);
                let rhs = v2.evaluate_expr(vars);

                if let Value::Int(a) = lhs
                    && let Value::Int(b) = rhs
                {
                    Value::Int(a % b)
                } else {
                    panic!("Tried to modulo a non-int!")
                }
            }
            Expr::Abs(v) => {
                // !unimplemented!()
                let rhs = v.evaluate_expr(vars);
                if let Value::Float(a) = rhs {
                    Value::Float(a.abs())
                } else if let Value::Int(a) = rhs {
                    Value::Int(a.abs())
                } else {
                    panic!("Tried to abs a non-number!")
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Variable(pub String);

#[derive(Clone, Debug, PartialEq)]
pub enum PimLang {
    Sequence(Box<PimLang>, Box<PimLang>),
    SetVar(Variable, Expr),
    Input(Variable),
    Output(Variable),
    If(Expr, Box<PimLang>, Box<PimLang>),
    While(Expr, Box<PimLang>),
    GetAddr(Variable),
    Dereference(Variable),
    NearAdd(Variable, Expr, Expr),
    NearMul(Variable, Expr, Expr),
    NearDot(Variable, Expr, Expr),
    NearChase(Variable, Expr, Expr),
}

use std::collections::HashMap;

// use crate::interpreter::{self, Expr::{BoolLiteral, FloatLiteral,IntLiteral}, PimLang::SetVar};

pub struct VariableStore(HashMap<Variable, Value>);

impl VariableStore {
    pub fn new() -> Self {
        VariableStore(HashMap::new())
    }
    pub fn interpret(&mut self, prog: &PimLang) {
        match prog {
            PimLang::Sequence(p1, p2) => {
                self.interpret(p1);
                self.interpret(p2);
            }
            PimLang::SetVar(v, e) => {
                self.0.insert(v.clone(), e.evaluate_expr(self));
            }
            PimLang::Input(v) => {
                unimplemented!()
            }
            PimLang::Output(v) => {
                let out_expr = self.0[v].clone();
                if let Value::Float(a) = out_expr {
                    println!("{}", a)
                } else if let Value::Int(a) = out_expr {
                    println!("{}", a)
                } else if let Value::Bool(a) = out_expr {
                    println!("{}", a)
                } else {
                    panic!("Something has gone wrong!")
                }
            }
            PimLang::If(e, p1, p2) => {
                let if_expr = e.evaluate_expr(self);
                let mut if_val = false;
                if let Value::Float(a) = if_expr {
                    if_val = a != 0.0;
                } else if let Value::Int(a) = if_expr {
                    if_val = a != 0;
                } else if let Value::Bool(a) = if_expr {
                    if_val = a;
                }
                if if_val {
                    self.interpret(p1);
                } else {
                    self.interpret(p2);
                }
            }
            PimLang::While(e, p) => loop {
                let if_expr = e.evaluate_expr(self);
                let mut if_val = false;
                if let Value::Float(a) = if_expr {
                    if_val = a != 0.0;
                } else if let Value::Int(a) = if_expr {
                    if_val = a != 0;
                } else if let Value::Bool(a) = if_expr {
                    if_val = a;
                }
                if !if_val {
                    break;
                }
                self.interpret(p);
            },
            PimLang::GetAddr(v) => {
                unimplemented!()
            }
            PimLang::Dereference(v) => {
                unimplemented!()
            }
            PimLang::NearAdd(store_v, v1, v2) => {
                self.0.insert(
                    store_v.clone(),
                    Expr::Add(Box::new(v1.clone()), Box::new(v2.clone())).evaluate_expr(self),
                );
                println!("Evaluating Add as PIM instruction...")
            }
            PimLang::NearMul(store_v, v1, v2) => {
                self.0.insert(
                    store_v.clone(),
                    Expr::Multiply(Box::new(v1.clone()), Box::new(v2.clone())).evaluate_expr(self),
                );
                println!("Evaluating Multiply as PIM instruction...")
            }
            PimLang::NearDot(store_v, v1, v2) => {
                unimplemented!()
            }
            PimLang::NearChase(store_v, v, e) => {
                unimplemented!()
            }
        }
    }
}

// pub enum Expr {
//     FloatLiteral(f32),
//     BoolLiteral(bool),
//     IntLiteral(isize),
//     Var(Variable),
//     Add(Box<Expr>, Box<Expr>),
//     Subtract(Box<Expr>, Box<Expr>),
//     Multiply(Box<Expr>, Box<Expr>),
//     Divide(Box<Expr>, Box<Expr>),
//     Less(Box<Expr>, Box<Expr>),
//     Equal(Box<Expr>, Box<Expr>),
//     Floor(Box<Expr>),
//     Ceiling(Box<Expr>),
//     Modulo(Box<Expr>, Box<Expr>),
//     Abs(Box<Expr>),
// }
#[test]
fn test_basic() {
    //
    let mut interpreter = VariableStore::new();

    // a = 2
    // b = 3 + 0.14
    // c = a + b
    // print(c)
    // while (a) {
    //   print(a)
    // }
    let prog = PimLang::Sequence(
        Box::new(PimLang::Sequence(
            Box::new(PimLang::SetVar(
                Variable("a".to_string()),
                Expr::IntLiteral(2), // Expr::Ceiling(Box::new(Expr::FloatLiteral(4.5))),
            )),
            Box::new(PimLang::SetVar(
                Variable("b".to_string()),
                Expr::Add(
                    Box::new(Expr::IntLiteral(3)),
                    Box::new(Expr::FloatLiteral(0.14)),
                ),
            )),
        )),
        Box::new(PimLang::SetVar(
            Variable("c".to_string()),
            Expr::Add(
                Box::new(Expr::Var(Variable("a".to_string()))),
                Box::new(Expr::Var(Variable("b".to_string()))),
            ),
        )),
    );
    interpreter.interpret(&prog);
    assert_eq!(interpreter.0[&Variable("a".to_string())], Value::Int(2));
    assert_eq!(
        interpreter.0[&Variable("b".to_string())],
        Value::Float(3.0 + 0.14)
    );
    assert_eq!(
        interpreter.0[&Variable("c".to_string())],
        Value::Float(2.0 + (3.0 + 0.14))
    );
    // let prog2 = interpreter.interpret(&prog);
}

#[test]
fn test_while() {
    // a = 10
    // b = 5
    // while (a < 20) {
    // a = a + 1
    // b = b + 0.5
    // }
    let prog = PimLang::Sequence(
        Box::new(PimLang::SetVar(
            Variable("a".to_string()),
            Expr::IntLiteral(10),
        )),
        Box::new(PimLang::Sequence(
            Box::new(PimLang::SetVar(
                Variable("b".to_string()),
                Expr::IntLiteral(5),
            )),
            Box::new(PimLang::Sequence(
                Box::new(PimLang::While(
                    Expr::Less(
                        Box::new(Expr::Var(Variable("a".to_string()))),
                        Box::new(Expr::IntLiteral(20)),
                    ),
                    Box::new(PimLang::SetVar(
                        Variable("a".to_string()),
                        Expr::Add(
                            Box::new(Expr::Var(Variable("a".to_string()))),
                            Box::new(Expr::IntLiteral(1)),
                        ),
                    )),
                )),
                Box::new(PimLang::Output(Variable("a".to_string()))),
            )),
        )),
    );
    let mut interpreter = VariableStore::new();
    interpreter.interpret(&prog);
    assert_eq!(interpreter.0[&Variable("a".to_string())], Value::Int(20));
    assert_eq!(interpreter.0[&Variable("b".to_string())], Value::Int(5));
}
