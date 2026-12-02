// use self::Expr::{BoolLiteral, FloatLiteral, IntLiteral};
// use self::PimLang::SetVar;

// can't implement Copy
#[derive(Clone, Debug, PartialEq)]

pub enum Value {
    FloatLiteral(f32),
    BoolLiteral(bool),
    IntLiteral(isize),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    FloatLiteral(f32),
    BoolLiteral(bool),
    IntLiteral(isize),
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
    fn evaluate_expr(&self) -> Value {
        match self {
            Expr::FloatLiteral(v) => Value::FloatLiteral(*v),
            Expr::BoolLiteral(v) => Value::BoolLiteral(*v),
            Expr::IntLiteral(v) => Value::IntLiteral(*v),
            Expr::Add(v1, v2) => {
                let lhs = v1.evaluate_expr();
                let rhs = v2.evaluate_expr();

                if let Value::FloatLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::FloatLiteral(a + b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::FloatLiteral(a + (b as f32))
                    } else {
                        panic!("Tried to add non-number!")
                    }
                } else if let Value::IntLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::FloatLiteral((a as f32) + b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::IntLiteral(a + b)
                    } else {
                        panic!("Tried to add non-number!")
                    }
                } else {
                    panic!("Tried to add non-number!")
                }
            }
            Expr::Subtract(v1, v2) => {
                let lhs = v1.evaluate_expr(); //v1.evaluate_expr();
                let rhs = v2.evaluate_expr(); //v2.evaluate_expr();

                if let Value::FloatLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::FloatLiteral(a - b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::FloatLiteral(a - (b as f32))
                    } else {
                        panic!("Tried to subtract non-number!")
                    }
                } else if let Value::IntLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::FloatLiteral((a as f32) - b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::IntLiteral(a - b)
                    } else {
                        panic!("Tried to subtract non-number!")
                    }
                } else {
                    panic!("Tried to subtract non-number!")
                }
            }
            Expr::Multiply(v1, v2) => {
                let lhs = v1.evaluate_expr();
                let rhs = v2.evaluate_expr();

                if let Value::FloatLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::FloatLiteral(a * b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::FloatLiteral(a * (b as f32))
                    } else {
                        panic!("Tried to multiply non-number!")
                    }
                } else if let Value::IntLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::FloatLiteral((a as f32) * b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::IntLiteral(a * b)
                    } else {
                        panic!("Tried to multiply non-number!")
                    }
                } else {
                    panic!("Tried to multiply non-number!")
                }
            }
            Expr::Divide(v1, v2) => {
                let lhs = v1.evaluate_expr();
                let rhs = v2.evaluate_expr();

                if let Value::FloatLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::FloatLiteral(a / b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::FloatLiteral(a / (b as f32))
                    } else {
                        panic!("Tried to divide non-number!")
                    }
                } else if let Value::IntLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::FloatLiteral((a as f32) / b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::IntLiteral(a / b)
                    } else {
                        panic!("Tried to divide non-number!")
                    }
                } else {
                    panic!("Tried to divide non-number!")
                }
            }
            Expr::Less(v1, v2) => {
                let lhs = v1.evaluate_expr();
                let rhs = v2.evaluate_expr();

                if let Value::FloatLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::BoolLiteral(a < b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::BoolLiteral(a < (b as f32))
                    }
                    // bools get promoted to floats when compared in C
                    else if let Value::BoolLiteral(b) = rhs {
                        Value::BoolLiteral(a < b as isize as f32)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else if let Value::IntLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::BoolLiteral((a as f32) < b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::BoolLiteral(a < b)
                    } else if let Value::BoolLiteral(b) = rhs {
                        Value::BoolLiteral(a < b as isize)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else if let Value::BoolLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::BoolLiteral(((a as isize) as f32) < b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::BoolLiteral((a as isize) < b)
                    } else if let Value::BoolLiteral(b) = rhs {
                        Value::BoolLiteral(a < b)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else {
                    panic!("Tried to compare non-number!")
                }
            }
            Expr::Equal(v1, v2) => {
                let lhs = v1.evaluate_expr();
                let rhs = v2.evaluate_expr();

                if let Value::FloatLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::BoolLiteral(a == b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::BoolLiteral(a == (b as f32))
                    } else if let Value::BoolLiteral(b) = rhs {
                        Value::BoolLiteral(a == b as isize as f32)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else if let Value::IntLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::BoolLiteral((a as f32) == b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::BoolLiteral(a == b)
                    } else if let Value::BoolLiteral(b) = rhs {
                        Value::BoolLiteral(a == b as isize)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else if let Value::BoolLiteral(a) = lhs {
                    if let Value::FloatLiteral(b) = rhs {
                        Value::BoolLiteral(((a as isize) as f32) == b)
                    } else if let Value::IntLiteral(b) = rhs {
                        Value::BoolLiteral((a as isize) == b)
                    } else if let Value::BoolLiteral(b) = rhs {
                        Value::BoolLiteral(a == b)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else {
                    panic!("Tried to compare non-number!")
                }
            }
            Expr::Floor(v) => {
                let rhs = v.evaluate_expr();
                if let Value::FloatLiteral(a) = rhs {
                    Value::FloatLiteral(a.floor())
                } else {
                    panic!("Tried to floor a non-float!")
                }
            }
            Expr::Ceiling(v) => {
                let rhs = v.evaluate_expr();
                if let Value::FloatLiteral(a) = rhs {
                    Value::FloatLiteral(a.ceil())
                } else {
                    panic!("Tried to ceil a non-float!")
                }
            }
            Expr::Modulo(v1, v2) => {
                let lhs = v1.evaluate_expr();
                let rhs = v2.evaluate_expr();
                
                if let Value::IntLiteral(a) = lhs
                    && let Value::IntLiteral(b) = rhs
                {
                    Value::IntLiteral(a % b)
                } else {
                    panic!("Tried to modulo a non-int!")
                }
            }
            Expr::Abs(v) => {
                // !unimplemented!()
                let rhs = v.evaluate_expr();
                if let Value::FloatLiteral(a) = rhs {
                    Value::FloatLiteral(a.abs())
                } else if let Value::IntLiteral(a) = rhs {
                    Value::IntLiteral(a.abs())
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
                self.0.insert(v.clone(), e.evaluate_expr());
            }
            PimLang::Input(v) => {
                unimplemented!()
            }
            PimLang::Output(v) => {
                let out_expr = self.0[v].clone();
                if let Value::FloatLiteral(a) = out_expr {
                    println!("{}", a)
                } else if let Value::IntLiteral(a) = out_expr {
                    println!("{}", a)
                } else if let Value::BoolLiteral(a) = out_expr {
                    println!("{}", a)
                } else {
                    panic!("Something has gone wrong!")
                }
            }
            PimLang::If(e, p1, p2) => {
                let if_expr = e.clone().evaluate_expr();
                let mut if_val = false;
                if let Value::FloatLiteral(a) = if_expr {
                    if_val = a != 0.0;
                } else if let Value::IntLiteral(a) = if_expr {
                    if_val = a != 0;
                } else if let Value::BoolLiteral(a) = if_expr {
                    if_val = a;
                }
                if if_val {
                    self.interpret(p1);
                } else {
                    self.interpret(p2);
                }
            }
            PimLang::While(e, p) => {
                loop {
                    let if_expr = e.clone().evaluate_expr();
                    let mut if_val = false;
                    if let Value::FloatLiteral(a) = if_expr {
                        if_val = a != 0.0;
                    } else if let Value::IntLiteral(a) = if_expr {
                        if_val = a != 0;
                    } else if let Value::BoolLiteral(a) = if_expr {
                        if_val = a;
                    }
                    if !if_val {
                        break;
                    }
                    self.interpret(p);
                }
            }
            PimLang::GetAddr(v) => {
                unimplemented!()
            }
            PimLang::Dereference(v) => {
                unimplemented!()
            }
            PimLang::NearAdd(store_v, v1, v2) => {
                self.0.insert(
                    store_v.clone(),
                    Expr::Add(Box::new(v1.clone()), Box::new(v2.clone())).evaluate_expr(),
                );
                println!("Evaluating Add as PIM instruction...")
            }
            PimLang::NearMul(store_v, v1, v2) => {
                self.0.insert(
                    store_v.clone(),
                    Expr::Multiply(Box::new(v1.clone()), Box::new(v2.clone())).evaluate_expr(),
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
