// use self::Expr::{BoolLiteral, FloatLiteral, IntLiteral};
// use self::PimLang::SetVar;

// can't implement Copy
#[derive(Clone, Debug, PartialEq, Copy)]

pub enum Value {
    Float(f32),
    Bool(bool),
    Int(isize),
    Ptr(usize),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Literal(Value),
    Var(Variable),
    Add(Box<Expr>, Box<Expr>),
    Subtract(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    Divide(Box<Expr>, Box<Expr>),
    Less(Box<Expr>, Box<Expr>),
    Greater(Box<Expr>, Box<Expr>),
    Equal(Box<Expr>, Box<Expr>),
    NEqual(Box<Expr>, Box<Expr>),
    Floor(Box<Expr>),
    Ceiling(Box<Expr>),
    Modulo(Box<Expr>, Box<Expr>),
    Abs(Box<Expr>),
    Addr(Variable),
    Deref(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
}

// use std::ops::Add;
// impl Add for Expr {
//     type Output = Self;
//     fn add (self, rhs: Expr) -> Expr {

//     }
// }
impl Expr {
    fn is_true(v: &Value) -> bool {
        match v {
            Value::Bool(b) => *b,
            Value::Float(f) => *f != 0.0,
            Value::Int(i) => *i != 0,
            Value::Ptr(p) => *p != 0,
        }
    }
    fn evaluate_expr(&self, vars: &VariableStore) -> Value {
        match self {
            Expr::Literal(v) => *v,
            Expr::Var(v) => vars.mem[*vars.env.get(v).unwrap()],
            Expr::Addr(v) => Value::Ptr(*vars.env.get(v).unwrap()),
            Expr::And(e1, e2) => Value::Bool(
                Expr::is_true(&e1.evaluate_expr(vars)) && Expr::is_true(&e2.evaluate_expr(vars)),
            ),
            Expr::Or(e1, e2) => Value::Bool(
                Expr::is_true(&e1.evaluate_expr(vars)) || Expr::is_true(&e2.evaluate_expr(vars)),
            ),
            Expr::Not(e) => Value::Bool(!Expr::is_true(&e.evaluate_expr(vars))),
            Expr::Deref(e) => match e.evaluate_expr(vars) {
                Value::Ptr(a) => vars.mem[a],
                other => panic!("Deref must be pointer {:?}", other),
            },
            Expr::Add(v1, v2) => {
                let lhs = v1.evaluate_expr(vars);
                let rhs = v2.evaluate_expr(vars);

                // pointer arithmetic: p + i is the address i slots after p
                if let Value::Ptr(p) = lhs
                    && let Value::Int(i) = rhs
                {
                    return Value::Ptr((p as isize + i) as usize);
                }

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
                } else {
                    panic!("Tried to compare non-number!")
                }
            }
            Expr::Greater(v1, v2) => {
                let lhs = v1.evaluate_expr(vars);
                let rhs = v2.evaluate_expr(vars);

                if let Value::Float(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Bool(a > b)
                    } else if let Value::Int(b) = rhs {
                        Value::Bool(a > (b as f32))
                    }
                    // bools get promoted to floats when compared in C
                    else if let Value::Bool(b) = rhs {
                        Value::Bool(a > b as isize as f32)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else if let Value::Int(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Bool((a as f32) > b)
                    } else if let Value::Int(b) = rhs {
                        Value::Bool(a > b)
                    } else if let Value::Bool(b) = rhs {
                        Value::Bool(a > b as isize)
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
            Expr::NEqual(v1, v2) => {
                let lhs = v1.evaluate_expr(vars);
                let rhs = v2.evaluate_expr(vars);

                if let Value::Float(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Bool(a != b)
                    } else if let Value::Int(b) = rhs {
                        Value::Bool(a != (b as f32))
                    } else if let Value::Bool(b) = rhs {
                        Value::Bool(a != b as isize as f32)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else if let Value::Int(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Bool((a as f32) != b)
                    } else if let Value::Int(b) = rhs {
                        Value::Bool(a != b)
                    } else if let Value::Bool(b) = rhs {
                        Value::Bool(a != b as isize)
                    } else {
                        panic!("Tried to compare non-number!")
                    }
                } else if let Value::Bool(a) = lhs {
                    if let Value::Float(b) = rhs {
                        Value::Bool(((a as isize) as f32) != b)
                    } else if let Value::Int(b) = rhs {
                        Value::Bool((a as isize) != b)
                    } else if let Value::Bool(b) = rhs {
                        Value::Bool(a != b)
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
    For(
        Expr,         /* Bool op */
        Box<PimLang>, /* SetVar */
        Box<PimLang>, /* inner loop */
    ),
    NearAdd(Variable, Expr, Expr),
    NearMul(Variable, Expr, Expr),
    NearDot(Variable, Expr, Expr, Expr), // dst = dot(a, b, n)
    NearChase(Variable, Expr, Expr),
    Store(Expr, Expr),     // *p = 4
    Alloc(Variable, Expr), // v = new array of n slots
}

use std::collections::HashMap;
use std::io::BufRead;

// use crate::interpreter::{self, Expr::{BoolLiteral, FloatLiteral,IntLiteral}, PimLang::SetVar};

pub struct VariableStore {
    env: HashMap<Variable, usize>, // Variables store pointers
    mem: Vec<Value>,               // Actually values
    input: Box<dyn BufRead>,       // Where Input reads from (stdin by default)
}
// pub struct VariableStore(HashMap<Variable, Value>);

// Parses one line of Input: true/false, then an int, then a float
fn parse_input(s: &str) -> Value {
    match s {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => {
            if let Ok(i) = s.parse::<isize>() {
                Value::Int(i)
            } else if let Ok(f) = s.parse::<f32>() {
                Value::Float(f)
            } else {
                panic!("Input: can't parse {:?} as a number or bool", s)
            }
        }
    }
}

impl VariableStore {
    pub fn new() -> Self {
        Self::with_input(Box::new(std::io::BufReader::new(std::io::stdin())))
    }
    // Reads Input from `input` instead of stdin (e.g. a string in tests)
    pub fn with_input(input: Box<dyn BufRead>) -> Self {
        VariableStore {
            env: HashMap::new(),
            mem: Vec::new(),
            input,
        }
    }
    pub fn interpret(&mut self, prog: &PimLang) {
        match prog {
            PimLang::Sequence(p1, p2) => {
                self.interpret(p1);
                self.interpret(p2);
            }
            PimLang::SetVar(v, e) => {
                if self.env.contains_key(v) {
                    self.mem[self.env[v]] = e.evaluate_expr(self);
                } else {
                    self.mem.push(e.evaluate_expr(self));
                    self.env.insert(v.clone(), self.mem.len() - 1); // Save address
                }
            }
            PimLang::Input(v) => {
                let mut line = String::new();
                let n = self
                    .input
                    .read_line(&mut line)
                    .expect("Input: failed to read");
                if n == 0 {
                    panic!("Input: reached end of input")
                }
                let val = parse_input(line.trim());
                // go through SetVar so an existing slot (and pointers to it) is reused
                self.interpret(&PimLang::SetVar(v.clone(), Expr::Literal(val)));
            }
            PimLang::Output(v) => {
                let out_expr = &self.mem[self.env[v]];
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
                let if_val = Expr::is_true(&if_expr);
                if if_val {
                    self.interpret(p1);
                } else {
                    self.interpret(p2);
                }
            }
            PimLang::While(e, p) => loop {
                let if_expr = e.evaluate_expr(self);
                let if_val = Expr::is_true(&if_expr);
                if !if_val {
                    break;
                }
                self.interpret(p);
            },
            PimLang::For(e, set2, in_loop) => loop {
                // break condition
                let if_expr = e.evaluate_expr(self);
                let if_val = Expr::is_true(&if_expr);
                if !if_val {
                    break;
                }
                // update variable
                self.interpret(in_loop);
                self.interpret(set2);
            },
            PimLang::NearAdd(store_v, v1, v2) => {
                self.interpret(&PimLang::SetVar(
                    store_v.clone(),
                    Expr::Add(Box::new(v1.clone()), Box::new(v2.clone())),
                ));

                println!("Evaluating Add as PIM instruction...")
            }
            PimLang::NearMul(store_v, v1, v2) => {
                self.interpret(&PimLang::SetVar(
                    store_v.clone(),
                    Expr::Multiply(Box::new(v1.clone()), Box::new(v2.clone())),
                ));

                println!("Evaluating Multiply as PIM instruction...")
            }
            PimLang::NearDot(store_v, a, b, n) => {
                let (Value::Ptr(a), Value::Ptr(b)) = (a.evaluate_expr(self), b.evaluate_expr(self))
                else {
                    panic!("NearDot needs two array pointers")
                };
                let Value::Int(n) = n.evaluate_expr(self) else {
                    panic!("NearDot length must be an int")
                };
                // acc = acc + a[i] * b[i], reusing Add/Multiply for int/float promotion
                let mut acc = Value::Int(0);
                for i in 0..n as usize {
                    acc = Expr::Add(
                        Box::new(Expr::Literal(acc)),
                        Box::new(Expr::Multiply(
                            Box::new(Expr::Literal(self.mem[a + i])),
                            Box::new(Expr::Literal(self.mem[b + i])),
                        )),
                    )
                    .evaluate_expr(self);
                }
                self.interpret(&PimLang::SetVar(store_v.clone(), Expr::Literal(acc)));
                println!("Evaluating Dot as PIM instruction...")
            }
            PimLang::Alloc(v, n) => {
                let Value::Int(n) = n.evaluate_expr(self) else {
                    panic!("Alloc size must be an int")
                };
                let base = self.mem.len();
                self.mem.resize(base + n as usize, Value::Int(0));
                self.interpret(&PimLang::SetVar(v.clone(), Expr::Literal(Value::Ptr(base))));
            }
            PimLang::NearChase(store_v, v, e) => {
                // __a__ = 0
                // store_v = v
                // while (__a__ < e) {
                //  store_v = *store_v
                //  __a__ = __a__ + 1
                // }
                let prog = PimLang::Sequence(
                    Box::new(PimLang::SetVar(store_v.clone(), v.clone())),
                    Box::new(PimLang::Sequence(
                        Box::new(PimLang::SetVar(
                            Variable("__a__".to_string()),
                            Expr::Literal(Value::Int(0)),
                        )),
                        Box::new(PimLang::While(
                            Expr::Less(
                                Box::new(Expr::Var(Variable("__a__".to_string()))),
                                Box::new(e.clone()),
                            ),
                            Box::new(PimLang::Sequence(
                                Box::new(PimLang::SetVar(
                                    store_v.clone(),
                                    Expr::Deref(Box::new(Expr::Var(store_v.clone()))),
                                )),
                                Box::new(PimLang::SetVar(
                                    Variable("__a__".to_string()),
                                    Expr::Add(
                                        Box::new(Expr::Var(Variable("__a__".to_string()))),
                                        Box::new(Expr::Literal(Value::Int(1))),
                                    ),
                                )),
                            )),
                        )),
                    )),
                );
                self.interpret(&prog);
            }
            PimLang::Store(e1, e2) => match e1.evaluate_expr(self) {
                Value::Ptr(a) => {
                    self.mem[a] = e2.evaluate_expr(self);
                }
                other => panic!("Store must use Value::Ptr {:?}", other),
            },
        }
    }
}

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
        Box::new(PimLang::SetVar(
            Variable("c".to_string()),
            Expr::Add(
                Box::new(Expr::Var(Variable("a".to_string()))),
                Box::new(Expr::Var(Variable("b".to_string()))),
            ),
        )),
    );
    interpreter.interpret(&prog);
    let a = &interpreter.mem[interpreter.env[&Variable("a".to_string())]];
    let b = &interpreter.mem[interpreter.env[&Variable("b".to_string())]];
    let c = &interpreter.mem[interpreter.env[&Variable("c".to_string())]];
    assert_eq!(*a, Value::Int(2));
    assert_eq!(*b, Value::Float(3.0 + 0.14));
    assert_eq!(*c, Value::Float(2.0 + (3.0 + 0.14)));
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
            Expr::Literal(Value::Int(10)),
        )),
        Box::new(PimLang::Sequence(
            Box::new(PimLang::SetVar(
                Variable("b".to_string()),
                Expr::Literal(Value::Int(5)),
            )),
            Box::new(PimLang::Sequence(
                Box::new(PimLang::While(
                    Expr::Less(
                        Box::new(Expr::Var(Variable("a".to_string()))),
                        Box::new(Expr::Literal(Value::Int(20))),
                    ),
                    Box::new(PimLang::SetVar(
                        Variable("a".to_string()),
                        Expr::Add(
                            Box::new(Expr::Var(Variable("a".to_string()))),
                            Box::new(Expr::Literal(Value::Int(1))),
                        ),
                    )),
                )),
                Box::new(PimLang::Output(Variable("a".to_string()))),
            )),
        )),
    );
    let mut interpreter = VariableStore::new();
    interpreter.interpret(&prog);
    let a = &interpreter.mem[interpreter.env[&Variable("a".to_string())]];
    let b = &interpreter.mem[interpreter.env[&Variable("b".to_string())]];

    assert_eq!(*a, Value::Int(20));
    assert_eq!(*b, Value::Int(5));
}

#[test]
fn test_for() {
    // sum = 0
    // i = 0
    // for (; i < 5; i = i + 1) {
    // sum = sum + i
    // }
    let prog = PimLang::Sequence(
        Box::new(PimLang::SetVar(
            Variable("sum".to_string()),
            Expr::Literal(Value::Int(0)),
        )),
        Box::new(PimLang::Sequence(
            Box::new(PimLang::SetVar(
                Variable("i".to_string()),
                Expr::Literal(Value::Int(0)),
            )),
            Box::new(PimLang::For(
                Expr::Less(
                    Box::new(Expr::Var(Variable("i".to_string()))),
                    Box::new(Expr::Literal(Value::Int(5))),
                ),
                Box::new(PimLang::SetVar(
                    Variable("i".to_string()),
                    Expr::Add(
                        Box::new(Expr::Var(Variable("i".to_string()))),
                        Box::new(Expr::Literal(Value::Int(1))),
                    ),
                )),
                Box::new(PimLang::SetVar(
                    Variable("sum".to_string()),
                    Expr::Add(
                        Box::new(Expr::Var(Variable("sum".to_string()))),
                        Box::new(Expr::Var(Variable("i".to_string()))),
                    ),
                )),
            )),
        )),
    );
    let mut interpreter = VariableStore::new();
    interpreter.interpret(&prog);
    let sum = &interpreter.mem[interpreter.env[&Variable("sum".to_string())]];
    let i = &interpreter.mem[interpreter.env[&Variable("i".to_string())]];

    // body runs for i = 0..4, so sum = 0 + 1 + 2 + 3 + 4
    assert_eq!(*sum, Value::Int(10));
    assert_eq!(*i, Value::Int(5));
}

#[test]
fn test_expr() {
    let mut interpreter = VariableStore::new();
    // a = (10.3 + 32) + ((5 % 2) * 2.4)
    let prog = PimLang::SetVar(
        Variable("a".to_string()),
        Expr::Add(
            Box::new(Expr::Add(
                Box::new(Expr::Literal(Value::Float(10.3))),
                Box::new(Expr::Literal(Value::Int(34))),
            )),
            Box::new(Expr::Multiply(
                Box::new(Expr::Modulo(
                    Box::new(Expr::Literal(Value::Int(5))),
                    Box::new(Expr::Literal(Value::Int(2))),
                )),
                Box::new(Expr::Literal(Value::Float(2.4))),
            )),
        ),
    );
    interpreter.interpret(&prog);
    let a = &interpreter.mem[interpreter.env[&Variable("a".to_string())]];

    assert_eq!(*a, Value::Float((10.3 + 34.0) + ((5 % 2) as f32 * 2.4)))
}

// Builds Sequence(s1, Sequence(s2, ...)) from a list of statements.
#[cfg(test)]
fn seq(stmts: Vec<PimLang>) -> PimLang {
    stmts
        .into_iter()
        .rev()
        .reduce(|rest, s| PimLang::Sequence(Box::new(s), Box::new(rest)))
        .expect("seq needs at least one statement")
}

#[test]
fn test_ptr_deref() {
    // x = 1
    // p = &x
    // pp = &p
    // x = 2
    // y = *p
    // z = **pp
    let v = |s: &str| Variable(s.to_string());
    let prog = seq(vec![
        PimLang::SetVar(v("x"), Expr::Literal(Value::Int(1))),
        PimLang::SetVar(v("p"), Expr::Addr(v("x"))),
        PimLang::SetVar(v("pp"), Expr::Addr(v("p"))),
        PimLang::SetVar(v("x"), Expr::Literal(Value::Int(2))),
        PimLang::SetVar(v("y"), Expr::Deref(Box::new(Expr::Var(v("p"))))),
        PimLang::SetVar(
            v("z"),
            Expr::Deref(Box::new(Expr::Deref(Box::new(Expr::Var(v("pp")))))),
        ),
    ]);
    let mut interpreter = VariableStore::new();
    interpreter.interpret(&prog);
    let get = |name: &str| interpreter.mem[interpreter.env[&v(name)]];

    // p holds x's address, and pp holds p's address
    assert_eq!(get("p"), Value::Ptr(interpreter.env[&v("x")]));
    assert_eq!(get("pp"), Value::Ptr(interpreter.env[&v("p")]));
    // reassigning x after taking its address is visible through p and pp
    assert_eq!(get("y"), Value::Int(2));
    assert_eq!(get("z"), Value::Int(2));
}

#[test]
fn test_ptr_store() {
    // x = 1
    // p = &x
    // pp = &p
    // *p = 5
    // **pp = *p + 1
    let v = |s: &str| Variable(s.to_string());
    let prog = seq(vec![
        PimLang::SetVar(v("x"), Expr::Literal(Value::Int(1))),
        PimLang::SetVar(v("p"), Expr::Addr(v("x"))),
        PimLang::SetVar(v("pp"), Expr::Addr(v("p"))),
        PimLang::Store(Expr::Var(v("p")), Expr::Literal(Value::Int(5))),
        PimLang::Store(
            Expr::Deref(Box::new(Expr::Var(v("pp")))),
            Expr::Add(
                Box::new(Expr::Deref(Box::new(Expr::Var(v("p"))))),
                Box::new(Expr::Literal(Value::Int(1))),
            ),
        ),
    ]);
    let mut interpreter = VariableStore::new();
    interpreter.interpret(&prog);
    let get = |name: &str| interpreter.mem[interpreter.env[&v(name)]];

    // both writes landed in x, and the pointers themselves are unchanged
    assert_eq!(get("x"), Value::Int(6));
    assert_eq!(get("p"), Value::Ptr(interpreter.env[&v("x")]));
}

#[test]
fn test_near_chase() {
    // x = 42
    // p1 = &x
    // p2 = &p1
    // p3 = &p2
    // r0 = near_chase(p3, 0)   // p3
    // r1 = near_chase(p3, 1)   // *p3
    // r2 = near_chase(p3, 2)   // **p3
    // r3 = near_chase(p3, 3)   // ***p3
    let v = |s: &str| Variable(s.to_string());
    let chase = |dst: &str, n: isize| {
        PimLang::NearChase(v(dst), Expr::Var(v("p3")), Expr::Literal(Value::Int(n)))
    };
    let prog = seq(vec![
        PimLang::SetVar(v("x"), Expr::Literal(Value::Int(42))),
        PimLang::SetVar(v("p1"), Expr::Addr(v("x"))),
        PimLang::SetVar(v("p2"), Expr::Addr(v("p1"))),
        PimLang::SetVar(v("p3"), Expr::Addr(v("p2"))),
        chase("r0", 0),
        chase("r1", 1),
        chase("r2", 2),
        chase("r3", 3),
    ]);
    let mut interpreter = VariableStore::new();
    interpreter.interpret(&prog);
    let get = |name: &str| interpreter.mem[interpreter.env[&v(name)]];
    let addr = |name: &str| Value::Ptr(interpreter.env[&v(name)]);

    // each extra step follows one more level of the chain
    assert_eq!(get("r0"), addr("p2"));
    assert_eq!(get("r1"), addr("p1"));
    assert_eq!(get("r2"), addr("x"));
    assert_eq!(get("r3"), Value::Int(42));
    // chasing reads through p3 without changing it
    assert_eq!(get("p3"), addr("p2"));
}

#[test]
fn test_near_dot() {
    // a = alloc(3)
    // b = alloc(3)
    // a[0..3] = {1, 2, 3}
    // b[0..3] = {4, 5.5, 6}
    // d = near_dot(a, b, 3)    // 1*4 + 2*5.5 + 3*6 = 33.0
    // a1 = a[1]                // *(a + 1)
    let v = |s: &str| Variable(s.to_string());
    let int = |n: isize| Expr::Literal(Value::Int(n));
    // a[i] = val   is   Store(a + i, val)
    let set = |arr: &str, i: isize, val: Expr| {
        PimLang::Store(
            Expr::Add(Box::new(Expr::Var(v(arr))), Box::new(int(i))),
            val,
        )
    };
    let prog = seq(vec![
        PimLang::Alloc(v("a"), int(3)),
        PimLang::Alloc(v("b"), int(3)),
        set("a", 0, int(1)),
        set("a", 1, int(2)),
        set("a", 2, int(3)),
        set("b", 0, int(4)),
        set("b", 1, Expr::Literal(Value::Float(5.5))),
        set("b", 2, int(6)),
        PimLang::NearDot(v("d"), Expr::Var(v("a")), Expr::Var(v("b")), int(3)),
        PimLang::SetVar(
            v("a1"),
            Expr::Deref(Box::new(Expr::Add(
                Box::new(Expr::Var(v("a"))),
                Box::new(int(1)),
            ))),
        ),
    ]);
    let mut interpreter = VariableStore::new();
    interpreter.interpret(&prog);
    let get = |name: &str| interpreter.mem[interpreter.env[&v(name)]];

    assert_eq!(get("d"), Value::Float(33.0));
    assert_eq!(get("a1"), Value::Int(2));
}

#[test]
fn test_input() {
    // x = 0
    // p = &x
    // input(a)        // 5
    // input(b)        // 2.5
    // input(c)        // true
    // input(x)        // "  -7  "
    // s = a + b
    // y = *p
    let v = |s: &str| Variable(s.to_string());
    let prog = seq(vec![
        PimLang::SetVar(v("x"), Expr::Literal(Value::Int(0))),
        PimLang::SetVar(v("p"), Expr::Addr(v("x"))),
        PimLang::Input(v("a")),
        PimLang::Input(v("b")),
        PimLang::Input(v("c")),
        PimLang::Input(v("x")),
        PimLang::SetVar(
            v("s"),
            Expr::Add(Box::new(Expr::Var(v("a"))), Box::new(Expr::Var(v("b")))),
        ),
        PimLang::SetVar(v("y"), Expr::Deref(Box::new(Expr::Var(v("p"))))),
    ]);
    let input = "5\n2.5\ntrue\n  -7  \n";
    let mut interpreter = VariableStore::with_input(Box::new(input.as_bytes()));
    interpreter.interpret(&prog);
    let get = |name: &str| interpreter.mem[interpreter.env[&v(name)]];

    assert_eq!(get("a"), Value::Int(5));
    assert_eq!(get("b"), Value::Float(2.5));
    assert_eq!(get("c"), Value::Bool(true));
    assert_eq!(get("s"), Value::Float(7.5));
    // input into x landed in x's existing slot, so p still sees it
    assert_eq!(get("y"), Value::Int(-7));
}

#[test]
fn test_logic() {
    let v = |s: &str| Variable(s.to_string());
    let lit = |x: Value| Box::new(Expr::Literal(x));
    let var = |s: &str| Box::new(Expr::Var(v(s)));
    let (t, f) = (Value::Bool(true), Value::Bool(false));

    // count = 3
    // max_iter = 10
    // diff = 0.5
    // e = 0.01
    // go = count < max_iter && diff > e
    // stop = !(count < max_iter) || !(diff > e)
    let prog = seq(vec![
        PimLang::SetVar(v("count"), Expr::Literal(Value::Int(3))),
        PimLang::SetVar(v("max_iter"), Expr::Literal(Value::Int(10))),
        PimLang::SetVar(v("diff"), Expr::Literal(Value::Float(0.5))),
        PimLang::SetVar(v("e"), Expr::Literal(Value::Float(0.01))),
        PimLang::SetVar(
            v("go"),
            Expr::And(
                Box::new(Expr::Less(var("count"), var("max_iter"))),
                Box::new(Expr::Greater(var("diff"), var("e"))),
            ),
        ),
        PimLang::SetVar(
            v("stop"),
            Expr::Or(
                Box::new(Expr::Not(Box::new(Expr::Less(
                    var("count"),
                    var("max_iter"),
                )))),
                Box::new(Expr::Not(Box::new(Expr::Greater(var("diff"), var("e"))))),
            ),
        ),
    ]);
    let mut interpreter = VariableStore::new();
    interpreter.interpret(&prog);
    let get = |name: &str| interpreter.mem[interpreter.env[&v(name)]];
    let eval = |e: Expr| e.evaluate_expr(&interpreter);

    assert_eq!(get("go"), t);
    assert_eq!(get("stop"), f);

    // full truth tables
    for (a, b) in [(false, false), (false, true), (true, false), (true, true)] {
        let (va, vb) = (Value::Bool(a), Value::Bool(b));
        assert_eq!(eval(Expr::And(lit(va), lit(vb))), Value::Bool(a && b));
        assert_eq!(eval(Expr::Or(lit(va), lit(vb))), Value::Bool(a || b));
    }
    assert_eq!(eval(Expr::Not(lit(t))), f);
    assert_eq!(eval(Expr::Not(lit(f))), t);

    // ints and floats are true when non-zero, like C, and the result is always a Bool
    assert_eq!(
        eval(Expr::And(lit(Value::Int(2)), lit(Value::Float(0.5)))),
        t
    );
    assert_eq!(eval(Expr::And(lit(Value::Int(2)), lit(Value::Int(0)))), f);
    assert_eq!(
        eval(Expr::Or(lit(Value::Float(0.0)), lit(Value::Int(-1)))),
        t
    );
    assert_eq!(
        eval(Expr::Or(lit(Value::Float(0.0)), lit(Value::Int(0)))),
        f
    );
    assert_eq!(eval(Expr::Not(lit(Value::Int(0)))), t);
    assert_eq!(eval(Expr::Not(lit(Value::Float(3.5)))), f);

    // short-circuit, like C: once the left side decides the answer the right
    // side is skipped. "missing" was never set, so evaluating it would panic.
    assert_eq!(eval(Expr::And(lit(f), var("missing"))), f);
    assert_eq!(eval(Expr::Or(lit(t), var("missing"))), t);
}

// arr[idx]
#[cfg(test)]
fn load(arr: &str, idx: Expr) -> Expr {
    Expr::Deref(Box::new(Expr::Add(
        Box::new(Expr::Var(Variable(arr.to_string()))),
        Box::new(idx),
    )))
}

// arr[idx] = val
#[cfg(test)]
fn store(arr: &str, idx: Expr, val: Expr) -> PimLang {
    PimLang::Store(
        Expr::Add(
            Box::new(Expr::Var(Variable(arr.to_string()))),
            Box::new(idx),
        ),
        val,
    )
}

// graph vertices
// graph successors
#[cfg(test)]
fn build_graph(n_verts: isize, pairs: &[(isize, isize)]) -> PimLang {
    let mut offsets: Vec<isize> = Vec::new();
    let mut edges: Vec<isize> = Vec::new();

    // vertex 0's successors start at index 0
    offsets.push(0);

    for v in 0..n_verts {
        // add every successor of v to the end of edges
        for i in 0..pairs.len() {
            let src = pairs[i].0;
            let dst = pairs[i].1;
            if src == v {
                edges.push(dst);
            }
        }
        // v's successors end here, so the next vertex's start here
        offsets.push(edges.len() as isize);
    }

    // write PimLang statements that put the graph in memory
    let mut prog: Vec<PimLang> = Vec::new();

    // N = n_verts
    prog.push(PimLang::SetVar(
        Variable("N".to_string()),
        Expr::Literal(Value::Int(n_verts)),
    ));

    // pagerank = alloc(N)
    // next_pagerank = alloc(N)
    // (the PageRank program fills in their values)
    prog.push(PimLang::Alloc(
        Variable("pagerank".to_string()),
        Expr::Literal(Value::Int(n_verts)),
    ));
    prog.push(PimLang::Alloc(
        Variable("next_pagerank".to_string()),
        Expr::Literal(Value::Int(n_verts)),
    ));

    // offsets = alloc(N + 1)
    // offsets[i] = ...
    prog.push(PimLang::Alloc(
        Variable("offsets".to_string()),
        Expr::Literal(Value::Int(offsets.len() as isize)),
    ));
    for i in 0..offsets.len() {
        prog.push(store(
            "offsets",
            Expr::Literal(Value::Int(i as isize)),
            Expr::Literal(Value::Int(offsets[i])),
        ));
    }

    // edges = alloc(number of edges)
    // edges[i] = ...
    prog.push(PimLang::Alloc(
        Variable("edges".to_string()),
        Expr::Literal(Value::Int(edges.len() as isize)),
    ));
    for i in 0..edges.len() {
        prog.push(store(
            "edges",
            Expr::Literal(Value::Int(i as isize)),
            Expr::Literal(Value::Int(edges[i])),
        ));
    }

    seq(prog)
}

// 1 parallel_for (v: graph.vertices) {
// 2 v.pagerank = 1.0 / graph.num_vertices;
// 3 v.next_pagerank = 0.15 / graph.num_vertices;
// 4 }
// 5 count = 0;
// 6 do {
// 7 parallel_for (v: graph.vertices) {
// 8 delta = 0.85 * v.pagerank / v.out_degree;
// 9 for (w: v.successors) {
// 10 atomic w.next_pagerank += delta;
// 11 }
// 12 }
// 13 diff = 0.0;
// 14 parallel_for (v: graph.vertices) {
// 15 atomic diff += abs(v.next_pagerank - v.pagerank);
// 16 v.pagerank = v.next_pagerank;
// 17 v.next_pagerank = 0.15 / graph.num_vertices;
// 18 }
// 19 } while (++count < max_iteration && diff > e);
#[test]
fn test_pagerank() {
    // N: num verticies
    // pagerank: size N
    // next_pagerank: size N
    // offsets: size N + 1, start of each vertices edges
    // edges: size E, stores edges
    let build = build_graph(4, &[(0, 1), (0, 2), (1, 2), (2, 3)]);
    let mut interpreter = VariableStore::new();

    // A bunch of helper functions ( we need parser )
    let var = |s: &str| Variable(s.to_string());
    let get = |s: &str| Expr::Var(Variable(s.to_string()));
    let int = |n: isize| Expr::Literal(Value::Int(n));
    let float = |n: f32| Expr::Literal(Value::Float(n));
    let add = |a: Expr, b: Expr| Expr::Add(Box::new(a), Box::new(b));
    let sub = |a: Expr, b: Expr| Expr::Subtract(Box::new(a), Box::new(b));
    let mul = |a: Expr, b: Expr| Expr::Multiply(Box::new(a), Box::new(b));
    let div = |a: Expr, b: Expr| Expr::Divide(Box::new(a), Box::new(b));
    let less = |a: Expr, b: Expr| Expr::Less(Box::new(a), Box::new(b));
    let greater = |a: Expr, b: Expr| Expr::Greater(Box::new(a), Box::new(b));
    let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
    let abs = |a: Expr| Expr::Abs(Box::new(a));

    // i = start;
    // for (; i < end; i++) { body }
    let for_range = |i: &str, start: Expr, end: Expr, body: PimLang| {
        seq(vec![
            PimLang::SetVar(var(i), start),
            PimLang::For(
                less(get(i), end),
                Box::new(PimLang::SetVar(var(i), add(get(i), int(1)))),
                Box::new(body),
            ),
        ])
    };

    let prog = seq(vec![
        build,
        for_range(
            // 1
            "v",
            int(0),
            get("N"),
            seq(vec![
                store("pagerank", get("v"), div(float(1.0), get("N"))), // 2
                store("next_pagerank", get("v"), div(float(0.15), get("N"))), // 3
            ]),
        ),
        PimLang::SetVar(var("count"), int(0)),           // 5
        PimLang::SetVar(var("max_iteration"), int(100)), // wasn't defined in sudo code
        PimLang::SetVar(var("e"), float(0.0001)),        // wasn't defined in sudo code
        PimLang::SetVar(var("while_expr"), Expr::Literal(Value::Bool(true))), // convert do to while
        PimLang::While(
            // 7
            get("while_expr"),
            Box::new(seq(vec![for_range(
                "v",
                int(0),
                get("N"),
                seq(vec![
                    PimLang::SetVar(
                        // 8
                        var("delta"),
                        div(
                            mul(float(0.85), load("pagerank", get("v"))),
                            sub(
                                load("offsets", add(get("v"), int(1))),
                                load("offsets", get("v")),
                            ),
                        ),
                    ),
                    for_range(  // 9
                        "j",
                        load("offsets", get("v")),
                        load("offsets", add(get("v"), int(1))),
                        seq(vec![
                            PimLang::SetVar(var("w"), load("edges", get("j"))),
                            store(  // 10
                                "next_pagerank",
                                get("w"),
                                add(load("next_pagerank", get("w")), get("delta")),
                            ),
                        ]),
                    ),
                ]),
            )])),
        ),
    ]);

    interpreter.interpret(&prog);
}
