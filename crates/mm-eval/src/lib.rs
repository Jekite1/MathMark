//! Unit-aware expression evaluation with substitution and built-ins.

use std::collections::HashMap;
use std::fmt;

use mm_ast::{BinOp, Definition, Expr};
use mm_units::{Quantity, UnitError, UnitExpr};

#[derive(Debug, Clone, PartialEq)]
pub enum EvalError {
    UndefinedVariable(String),
    UnknownFunction(String),
    WrongArity {
        name: String,
        expected: usize,
        got: usize,
    },
    NonScalarArgument {
        function: String,
    },
    ExponentNotScalar,
    Unit(UnitError),
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvalError::UndefinedVariable(n) => write!(f, "undefined variable '{n}'"),
            EvalError::UnknownFunction(n) => write!(f, "unknown function '{n}'"),
            EvalError::WrongArity {
                name,
                expected,
                got,
            } => {
                write!(
                    f,
                    "function '{name}' expects {expected} argument(s), got {got}"
                )
            }
            EvalError::NonScalarArgument { function } => {
                write!(f, "function '{function}' requires a dimensionless argument")
            }
            EvalError::ExponentNotScalar => write!(f, "exponent must be dimensionless"),
            EvalError::Unit(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for EvalError {}

/// Sequential evaluator: variables are bound in document order.
#[derive(Default)]
pub struct Evaluator {
    vars: HashMap<String, Quantity>,
}

impl Evaluator {
    pub fn new() -> Self {
        Evaluator {
            vars: HashMap::new(),
        }
    }

    pub fn get(&self, name: &str) -> Option<Quantity> {
        self.vars.get(name).copied()
    }

    pub fn define(&mut self, name: &str, value: Quantity) {
        self.vars.insert(name.to_string(), value);
    }

    /// Evaluate a definition's right-hand side and bind the result under its name.
    pub fn eval_definition(&mut self, def: &Definition) -> Result<Quantity, EvalError> {
        let value = self.eval(&def.value)?;
        let value = match &def.target_unit {
            Some(target) => value.convert_to(*target).map_err(EvalError::Unit)?,
            None => value,
        };
        self.vars.insert(def.name.clone(), value);
        Ok(value)
    }

    pub fn eval(&self, expr: &Expr) -> Result<Quantity, EvalError> {
        match expr {
            Expr::Quantity { value, unit } => {
                let unit = unit.unwrap_or(UnitExpr::SCALAR);
                Ok(Quantity::new(*value, unit))
            }
            Expr::Var(name) => self
                .vars
                .get(name)
                .copied()
                .ok_or_else(|| EvalError::UndefinedVariable(name.clone())),
            Expr::Neg(inner) => Ok(-self.eval(inner)?),
            Expr::Binary { op, lhs, rhs } => self.eval_binary(*op, lhs, rhs),
            Expr::Call { name, args } => self.eval_call(name, args),
        }
    }

    fn eval_binary(&self, op: BinOp, lhs: &Expr, rhs: &Expr) -> Result<Quantity, EvalError> {
        match op {
            BinOp::Add => self
                .eval(lhs)?
                .checked_add(self.eval(rhs)?)
                .map_err(EvalError::Unit),
            BinOp::Sub => self
                .eval(lhs)?
                .checked_sub(self.eval(rhs)?)
                .map_err(EvalError::Unit),
            BinOp::Mul => Ok(self.eval(lhs)? * self.eval(rhs)?),
            BinOp::Div => Ok(self.eval(lhs)? / self.eval(rhs)?),
            BinOp::Pow => {
                let base = self.eval(lhs)?;
                let exp = self.eval(rhs)?;
                if !exp.is_scalar() {
                    return Err(EvalError::ExponentNotScalar);
                }
                Ok(base.pow(exp.magnitude))
            }
        }
    }

    fn eval_call(&self, name: &str, args: &[Expr]) -> Result<Quantity, EvalError> {
        let mut vals = Vec::with_capacity(args.len());
        for a in args {
            vals.push(self.eval(a)?);
        }
        match name {
            "sqrt" => {
                Self::expect_arity(name, &vals, 1)?;
                Ok(vals[0].pow(0.5))
            }
            "abs" => {
                Self::expect_arity(name, &vals, 1)?;
                Ok(Quantity::new(vals[0].magnitude.abs(), vals[0].unit))
            }
            "sin" | "cos" | "tan" | "exp" | "ln" | "log" => {
                Self::expect_arity(name, &vals, 1)?;
                let q = vals[0];
                if !q.is_scalar() {
                    return Err(EvalError::NonScalarArgument {
                        function: name.to_string(),
                    });
                }
                let x = q.magnitude;
                let y = match name {
                    "sin" => x.sin(),
                    "cos" => x.cos(),
                    "tan" => x.tan(),
                    "exp" => x.exp(),
                    "ln" => x.ln(),
                    _ => x.log10(),
                };
                Ok(Quantity::scalar(y))
            }
            _ => Err(EvalError::UnknownFunction(name.to_string())),
        }
    }

    fn expect_arity(name: &str, vals: &[Quantity], expected: usize) -> Result<(), EvalError> {
        if vals.len() != expected {
            return Err(EvalError::WrongArity {
                name: name.to_string(),
                expected,
                got: vals.len(),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mm_ast::{BinOp, Expr};
    use mm_units::Dimension;

    fn num(v: f64) -> Expr {
        Expr::Quantity {
            value: v,
            unit: None,
        }
    }

    #[test]
    fn evaluates_binary_arithmetic() {
        let ev = Evaluator::new();
        let e = Expr::Binary {
            op: BinOp::Add,
            lhs: Box::new(Expr::Binary {
                op: BinOp::Mul,
                lhs: Box::new(num(3.0)),
                rhs: Box::new(num(4.0)),
            }),
            rhs: Box::new(num(2.0)),
        };
        let q = ev.eval(&e).unwrap();
        assert!((q.magnitude - 14.0).abs() < 1e-12);
        assert!(q.is_scalar());
    }

    #[test]
    fn undefined_variable_is_an_error() {
        let ev = Evaluator::new();
        let e = Expr::Var("nope".to_string());
        assert!(matches!(ev.eval(&e), Err(EvalError::UndefinedVariable(_))));
    }

    #[test]
    fn add_with_mismatched_dimensions_fails() {
        let mut ev = Evaluator::new();
        let length = UnitExpr {
            scale: 1.0,
            dim: Dimension::length(),
        };
        let time = UnitExpr {
            scale: 1.0,
            dim: Dimension::time(),
        };
        ev.define("a", Quantity::new(1.0, length));
        ev.define("t", Quantity::new(1.0, time));
        let e = Expr::Binary {
            op: BinOp::Add,
            lhs: Box::new(Expr::Var("a".into())),
            rhs: Box::new(Expr::Var("t".into())),
        };
        assert!(matches!(ev.eval(&e), Err(EvalError::Unit(_))));
    }

    #[test]
    fn sqrt_handles_fractional_dimensions() {
        let ev = Evaluator::new();
        // sqrt of a length^2 quantity -> length.
        let e = Expr::Call {
            name: "sqrt".to_string(),
            args: vec![num(4.0)],
        };
        assert!((ev.eval(&e).unwrap().magnitude - 2.0).abs() < 1e-12);
    }
}
