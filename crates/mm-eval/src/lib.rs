//! Unit-aware expression evaluation with substitution and built-ins.

use std::collections::HashMap;
use std::fmt;

use mm_ast::{BinOp, ColumnRef, Definition, Expr};
use mm_units::{format_number, Quantity, UnitError, UnitExpr};

pub mod typeset;

#[derive(Debug, Clone, PartialEq)]
pub enum EvalError {
    UndefinedVariable(String),
    UnresolvedCell(ColumnRef),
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
            EvalError::UnresolvedCell(r) => write!(f, "unresolved cell reference '{r}'"),
            EvalError::UnknownFunction(n) => write!(f, "unknown function '{n}'"),
            EvalError::WrongArity {
                name,
                expected,
                got,
            } => write!(
                f,
                "function '{name}' expects {expected} argument(s), got {got}"
            ),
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
#[derive(Clone, Default)]
pub struct Evaluator {
    vars: HashMap<String, Quantity>,
}

impl Evaluator {
    pub fn new() -> Self {
        let mut vars = HashMap::new();
        vars.insert("pi".to_string(), Quantity::scalar(std::f64::consts::PI));
        Evaluator { vars }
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

    /// Evaluate an expression with `name` temporarily bound to `value`.
    pub fn eval_override(
        &self,
        expr: &Expr,
        name: &str,
        value: Quantity,
    ) -> Result<Quantity, EvalError> {
        let mut ev = self.clone();
        ev.define(name, value);
        ev.eval(expr)
    }

    /// Evaluate an expression without any table-cell context.
    pub fn eval(&self, expr: &Expr) -> Result<Quantity, EvalError> {
        self.eval_with(expr, &|_| None)
    }

    /// Evaluate an expression, resolving cell references through `resolve_cell`.
    pub fn eval_with<F>(&self, expr: &Expr, resolve_cell: &F) -> Result<Quantity, EvalError>
    where
        F: Fn(&ColumnRef) -> Option<Quantity>,
    {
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
            Expr::CellRef(reference) => {
                resolve_cell(reference).ok_or_else(|| EvalError::UnresolvedCell(reference.clone()))
            }
            Expr::Neg(inner) => Ok(-self.eval_with(inner, resolve_cell)?),
            Expr::Binary { op, lhs, rhs } => self.eval_binary_with(*op, lhs, rhs, resolve_cell),
            Expr::Call { name, args } => self.eval_call_with(name, args, resolve_cell),
        }
    }

    fn eval_binary_with<F>(
        &self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        resolve_cell: &F,
    ) -> Result<Quantity, EvalError>
    where
        F: Fn(&ColumnRef) -> Option<Quantity>,
    {
        match op {
            BinOp::Add => self
                .eval_with(lhs, resolve_cell)?
                .checked_add(self.eval_with(rhs, resolve_cell)?)
                .map_err(EvalError::Unit),
            BinOp::Sub => self
                .eval_with(lhs, resolve_cell)?
                .checked_sub(self.eval_with(rhs, resolve_cell)?)
                .map_err(EvalError::Unit),
            BinOp::Mul => {
                Ok(self.eval_with(lhs, resolve_cell)? * self.eval_with(rhs, resolve_cell)?)
            }
            BinOp::Div => {
                Ok(self.eval_with(lhs, resolve_cell)? / self.eval_with(rhs, resolve_cell)?)
            }
            BinOp::Pow => {
                let base = self.eval_with(lhs, resolve_cell)?;
                let exp = self.eval_with(rhs, resolve_cell)?;
                if !exp.is_scalar() {
                    return Err(EvalError::ExponentNotScalar);
                }
                Ok(base.pow(exp.magnitude))
            }
        }
    }

    fn eval_call_with<F>(
        &self,
        name: &str,
        args: &[Expr],
        resolve_cell: &F,
    ) -> Result<Quantity, EvalError>
    where
        F: Fn(&ColumnRef) -> Option<Quantity>,
    {
        let mut vals = Vec::with_capacity(args.len());
        for a in args {
            vals.push(self.eval_with(a, resolve_cell)?);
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

/// Render an expression to a human-readable string, using `·` for
/// multiplication and `√` for `sqrt`. When `substitute` is true, variables are
/// replaced by their numeric magnitudes (the "substituted" formula).
pub fn render(expr: &Expr, vars: &HashMap<String, Quantity>, substitute: bool) -> String {
    match expr {
        Expr::Quantity { value, unit } => {
            let q = Quantity::new(*value, unit.unwrap_or(UnitExpr::SCALAR));
            q.to_string()
        }
        Expr::Var(name) => {
            if substitute {
                vars.get(name)
                    .map(|q| format_number(q.magnitude))
                    .unwrap_or_else(|| name.clone())
            } else {
                name.clone()
            }
        }
        Expr::CellRef(reference) => reference.to_string(),
        Expr::Call { name, args } => {
            let inner: Vec<String> = args.iter().map(|a| render(a, vars, substitute)).collect();
            if name == "sqrt" && inner.len() == 1 {
                format!("√({})", inner[0])
            } else {
                format!("{name}({})", inner.join(", "))
            }
        }
        Expr::Neg(inner) => {
            let s = render(inner, vars, substitute);
            if matches!(inner.as_ref(), Expr::Binary { .. } | Expr::Neg(_)) {
                format!("-({s})")
            } else {
                format!("-{s}")
            }
        }
        Expr::Binary { op, lhs, rhs } => {
            let l = render(lhs, vars, substitute);
            let r = render(rhs, vars, substitute);
            match op {
                BinOp::Add => format!("{l} + {r}"),
                BinOp::Sub => format!("{l} - {r}"),
                BinOp::Mul => format!("{} · {}", wrap_additive(lhs, &l), wrap_additive(rhs, &r)),
                BinOp::Div => format!("{} / {}", wrap_additive(lhs, &l), wrap_additive(rhs, &r)),
                BinOp::Pow => {
                    let l = if matches!(lhs.as_ref(), Expr::Binary { .. } | Expr::Neg(_)) {
                        format!("({l})")
                    } else {
                        l
                    };
                    let r = if matches!(rhs.as_ref(), Expr::Binary { .. } | Expr::Neg(_)) {
                        format!("({r})")
                    } else {
                        r
                    };
                    format!("{l}^{r}")
                }
            }
        }
    }
}

fn wrap_additive(e: &Expr, s: &str) -> String {
    match e {
        Expr::Binary {
            op: BinOp::Add | BinOp::Sub,
            ..
        } => format!("({s})"),
        _ => s.to_string(),
    }
}

impl Evaluator {
    /// Render an expression, optionally substituting variable magnitudes.
    pub fn render(&self, expr: &Expr, substitute: bool) -> String {
        render(expr, &self.vars, substitute)
    }

    /// Render an expression as styled HTML (fractions, radicals, superscripts).
    pub fn render_html(&self, expr: &Expr, substitute: bool) -> String {
        typeset::render_html(expr, &self.vars, substitute)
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
    fn cell_ref_outside_table_is_an_error() {
        let ev = Evaluator::new();
        let e = Expr::CellRef(ColumnRef::Current {
            col: "H".to_string(),
        });
        assert!(matches!(ev.eval(&e), Err(EvalError::UnresolvedCell(_))));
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
        let e = Expr::Call {
            name: "sqrt".to_string(),
            args: vec![num(4.0)],
        };
        assert!((ev.eval(&e).unwrap().magnitude - 2.0).abs() < 1e-12);
    }

    #[test]
    fn eval_with_resolves_cells() {
        let ev = Evaluator::new();
        let e = Expr::Binary {
            op: BinOp::Mul,
            lhs: Box::new(Expr::CellRef(ColumnRef::Current { col: "H".into() })),
            rhs: Box::new(num(2.0)),
        };
        let resolver = |r: &ColumnRef| match r {
            ColumnRef::Current { col } if col == "H" => Some(Quantity::scalar(3.0)),
            _ => None,
        };
        let q = ev.eval_with(&e, &resolver).unwrap();
        assert!((q.magnitude - 6.0).abs() < 1e-12);
    }

    #[test]
    fn pi_constant_is_available() {
        let ev = Evaluator::new();
        let q = ev.get("pi").unwrap();
        assert!((q.magnitude - std::f64::consts::PI).abs() < 1e-12);
    }

    #[test]
    fn renders_formula_and_substitution() {
        // a * b^2  with a=2, b=3
        let expr = Expr::Binary {
            op: BinOp::Mul,
            lhs: Box::new(Expr::Var("a".into())),
            rhs: Box::new(Expr::Binary {
                op: BinOp::Pow,
                lhs: Box::new(Expr::Var("b".into())),
                rhs: Box::new(num(2.0)),
            }),
        };
        let mut vars = std::collections::HashMap::new();
        vars.insert("a".to_string(), Quantity::scalar(2.0));
        vars.insert("b".to_string(), Quantity::scalar(3.0));
        assert_eq!(render(&expr, &vars, false), "a · b^2");
        assert_eq!(render(&expr, &vars, true), "2 · 3^2");
    }
}
