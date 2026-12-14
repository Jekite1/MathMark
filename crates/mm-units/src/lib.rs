//! Physical units, dimensions, and conversion (SI + derived).
//!
//! The model is algebraic: a [`Quantity`] is a magnitude together with a
//! [`UnitExpr`] (a scale factor and a [`Dimension`]). Dimensions use fractional
//! `f64` exponents so compound units like `m^3/s` and powers like `H^(3/2)`
//! (`length^1.5`) are exact in the common cases.
//!
//! Affine temperature units (°C / degC and °F / degF) are registered with an
//! offset: coherent kelvin = magnitude * scale + offset. Arithmetic involving
//! affine units happens in coherent kelvin; differences are returned in K.

use std::collections::HashMap;
use std::fmt;

/// Base dimension indices into [`Dimension::0`].
pub const LENGTH: usize = 0;
pub const MASS: usize = 1;
pub const TIME: usize = 2;
pub const CURRENT: usize = 3;
pub const TEMPERATURE: usize = 4;
pub const AMOUNT: usize = 5;
pub const LUMINOUS_INTENSITY: usize = 6;

/// Number of SI base dimensions.
pub const DIM_COUNT: usize = 7;

/// Seven base SI dimensions with fractional exponents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dimension(pub [f64; DIM_COUNT]);

impl Dimension {
    pub const SCALAR: Dimension = Dimension([0.0; DIM_COUNT]);

    pub const fn length() -> Self {
        Dimension([1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0])
    }
    pub const fn mass() -> Self {
        Dimension([0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0])
    }
    pub const fn time() -> Self {
        Dimension([0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0])
    }
    pub const fn current() -> Self {
        Dimension([0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0])
    }
    pub const fn temperature() -> Self {
        Dimension([0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0])
    }
    pub const fn amount() -> Self {
        Dimension([0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0])
    }
    pub const fn luminous_intensity() -> Self {
        Dimension([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0])
    }

    // Derived dimensions.
    pub const fn volume() -> Self {
        Dimension([3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0])
    }
    pub const fn frequency() -> Self {
        Dimension([0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0])
    }
    pub const fn force() -> Self {
        Dimension([1.0, 1.0, -2.0, 0.0, 0.0, 0.0, 0.0])
    }
    pub const fn pressure() -> Self {
        Dimension([-1.0, 1.0, -2.0, 0.0, 0.0, 0.0, 0.0])
    }
    pub const fn energy() -> Self {
        Dimension([2.0, 1.0, -2.0, 0.0, 0.0, 0.0, 0.0])
    }
    pub const fn power() -> Self {
        Dimension([2.0, 1.0, -3.0, 0.0, 0.0, 0.0, 0.0])
    }
    pub const fn voltage() -> Self {
        Dimension([2.0, 1.0, -3.0, -1.0, 0.0, 0.0, 0.0])
    }
    pub const fn resistance() -> Self {
        Dimension([2.0, 1.0, -3.0, -2.0, 0.0, 0.0, 0.0])
    }

    pub fn is_scalar(self) -> bool {
        self.0.iter().all(|e| *e == 0.0)
    }

    pub fn pow(self, n: f64) -> Self {
        let mut out = [0.0; DIM_COUNT];
        for i in 0..DIM_COUNT {
            out[i] = self.0[i] * n;
        }
        Dimension(out)
    }

    /// Floating-point-tolerant equality for dimension checks.
    pub fn approx_eq(self, other: Self) -> bool {
        self.0
            .iter()
            .zip(other.0.iter())
            .all(|(a, b)| (a - b).abs() < 1e-9)
    }
}

// Dimension multiplication *adds* exponents — intentional, not a bug.
#[allow(clippy::suspicious_arithmetic_impl)]
impl std::ops::Mul for Dimension {
    type Output = Dimension;
    fn mul(self, rhs: Self) -> Self {
        let mut out = [0.0; DIM_COUNT];
        for i in 0..DIM_COUNT {
            out[i] = self.0[i] + rhs.0[i];
        }
        Dimension(out)
    }
}

// Dimension division *subtracts* exponents — intentional, not a bug.
#[allow(clippy::suspicious_arithmetic_impl)]
impl std::ops::Div for Dimension {
    type Output = Dimension;
    fn div(self, rhs: Self) -> Self {
        let mut out = [0.0; DIM_COUNT];
        for i in 0..DIM_COUNT {
            out[i] = self.0[i] - rhs.0[i];
        }
        Dimension(out)
    }
}

impl fmt::Display for Dimension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const BASE: [&str; DIM_COUNT] = ["m", "kg", "s", "A", "K", "mol", "cd"];
        let mut num: Vec<(&str, f64)> = Vec::new();
        let mut den: Vec<(&str, f64)> = Vec::new();
        for i in 0..DIM_COUNT {
            let e = self.0[i];
            if e > 0.0 {
                num.push((BASE[i], e));
            } else if e < 0.0 {
                den.push((BASE[i], -e));
            }
        }
        let render = |terms: &[(&str, f64)]| {
            terms
                .iter()
                .map(|(s, e)| {
                    if *e == 1.0 {
                        (*s).to_string()
                    } else {
                        format!("{s}^{}", format_number(*e))
                    }
                })
                .collect::<Vec<_>>()
                .join("·")
        };
        let num_s = render(&num);
        let den_s = render(&den);
        let den_len = den.len();
        match (num_s.is_empty(), den_s.is_empty()) {
            (true, true) => f.write_str(""),
            (false, true) => f.write_str(&num_s),
            (true, false) => {
                if den_len > 1 {
                    write!(f, "1/({den_s})")
                } else {
                    write!(f, "1/{den_s}")
                }
            }
            (false, false) => {
                if den_len > 1 {
                    write!(f, "{num_s}/({den_s})")
                } else {
                    write!(f, "{num_s}/{den_s}")
                }
            }
        }
    }
}

/// A unit expression: a scale factor (relative to coherent SI), a dimension,
/// and an offset for affine units (°C, °F). For linear units `offset == 0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitExpr {
    pub scale: f64,
    pub dim: Dimension,
    pub offset: f64,
}

impl UnitExpr {
    pub const SCALAR: UnitExpr = UnitExpr {
        scale: 1.0,
        dim: Dimension::SCALAR,
        offset: 0.0,
    };

    /// A linear unit (offset 0).
    pub fn linear(scale: f64, dim: Dimension) -> Self {
        UnitExpr {
            scale,
            dim,
            offset: 0.0,
        }
    }

    pub fn is_scalar(self) -> bool {
        self.dim.is_scalar()
    }

    pub fn is_affine(self) -> bool {
        self.offset != 0.0
    }

    pub fn pow(self, n: f64) -> Self {
        UnitExpr {
            scale: self.scale.powf(n),
            dim: self.dim.pow(n),
            offset: 0.0,
        }
    }
}

/// Map a (dimension, scale, offset) back to a registered unit symbol.
pub fn unit_symbol(dim: Dimension, scale: f64, offset: f64) -> Option<&'static str> {
    if offset != 0.0 {
        if (scale - 1.0).abs() < 1e-9 && (offset - 273.15).abs() < 1e-6 {
            return Some("°C");
        }
        if (scale - 5.0 / 9.0).abs() < 1e-9 && (offset - 255.372_222_222_222_2).abs() < 1e-4 {
            return Some("°F");
        }
        return None;
    }
    let candidates: &[(&str, Dimension, f64)] = &[
        ("m", Dimension::length(), 1.0),
        ("km", Dimension::length(), 1e3),
        ("cm", Dimension::length(), 1e-2),
        ("mm", Dimension::length(), 1e-3),
        ("kg", Dimension::mass(), 1.0),
        ("g", Dimension::mass(), 1e-3),
        ("t", Dimension::mass(), 1e3),
        ("s", Dimension::time(), 1.0),
        ("min", Dimension::time(), 60.0),
        ("h", Dimension::time(), 3600.0),
        ("A", Dimension::current(), 1.0),
        ("K", Dimension::temperature(), 1.0),
        ("mol", Dimension::amount(), 1.0),
        ("cd", Dimension::luminous_intensity(), 1.0),
        ("L", Dimension::volume(), 1e-3),
        ("N", Dimension::force(), 1.0),
        ("Pa", Dimension::pressure(), 1.0),
        ("kPa", Dimension::pressure(), 1e3),
        ("MPa", Dimension::pressure(), 1e6),
        ("GPa", Dimension::pressure(), 1e9),
        ("J", Dimension::energy(), 1.0),
        ("kJ", Dimension::energy(), 1e3),
        ("MJ", Dimension::energy(), 1e6),
        ("W", Dimension::power(), 1.0),
        ("kW", Dimension::power(), 1e3),
        ("MW", Dimension::power(), 1e6),
        ("Hz", Dimension::frequency(), 1.0),
        ("V", Dimension::voltage(), 1.0),
        ("Ohm", Dimension::resistance(), 1.0),
    ];
    for &(sym, d, s) in candidates {
        if d.approx_eq(dim) && (s - scale).abs() <= 1e-9 * s.abs().max(1.0) {
            return Some(sym);
        }
    }
    None
}

impl fmt::Display for UnitExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(sym) = unit_symbol(self.dim, self.scale, self.offset) {
            return f.write_str(sym);
        }
        write!(f, "{}", self.dim)
    }
}

impl std::ops::Mul for UnitExpr {
    type Output = UnitExpr;
    fn mul(self, rhs: Self) -> Self {
        UnitExpr {
            scale: self.scale * rhs.scale,
            dim: self.dim * rhs.dim,
            offset: 0.0,
        }
    }
}

impl std::ops::Div for UnitExpr {
    type Output = UnitExpr;
    fn div(self, rhs: Self) -> Self {
        UnitExpr {
            scale: self.scale / rhs.scale,
            dim: self.dim / rhs.dim,
            offset: 0.0,
        }
    }
}

/// A physical quantity: magnitude in [`UnitExpr`] units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quantity {
    pub magnitude: f64,
    pub unit: UnitExpr,
}

impl Quantity {
    pub fn scalar(value: f64) -> Self {
        Quantity {
            magnitude: value,
            unit: UnitExpr::SCALAR,
        }
    }

    pub fn new(value: f64, unit: UnitExpr) -> Self {
        Quantity {
            magnitude: value,
            unit,
        }
    }

    pub fn is_scalar(self) -> bool {
        self.unit.is_scalar()
    }

    /// Coherent SI value (affine temperatures become kelvin).
    fn to_coherent(self) -> Self {
        if self.unit.is_affine() {
            Quantity {
                magnitude: self.magnitude * self.unit.scale + self.unit.offset,
                unit: UnitExpr::linear(1.0, self.unit.dim),
            }
        } else {
            self
        }
    }

    pub fn pow(self, exp: f64) -> Self {
        let base = self.to_coherent();
        Quantity {
            magnitude: base.magnitude.powf(exp),
            unit: base.unit.pow(exp),
        }
    }

    /// Add two quantities of matching dimension. When either operand is affine
    /// the arithmetic happens in coherent kelvin and is converted back to
    /// `self`'s unit.
    pub fn checked_add(self, rhs: Self) -> Result<Self, UnitError> {
        if !self.unit.dim.approx_eq(rhs.unit.dim) {
            return Err(UnitError::dimension_mismatch(self.unit, rhs.unit));
        }
        if self.unit.is_affine() || rhs.unit.is_affine() {
            let sum = self.to_coherent().magnitude + rhs.to_coherent().magnitude;
            return Ok(Quantity {
                magnitude: (sum - self.unit.offset) / self.unit.scale,
                unit: self.unit,
            });
        }
        let rhs_in_lhs = rhs.magnitude * rhs.unit.scale / self.unit.scale;
        Ok(Quantity {
            magnitude: self.magnitude + rhs_in_lhs,
            unit: self.unit,
        })
    }

    /// Subtract two quantities of matching dimension. A difference involving
    /// an affine unit is returned as a coherent temperature difference (K).
    pub fn checked_sub(self, rhs: Self) -> Result<Self, UnitError> {
        if !self.unit.dim.approx_eq(rhs.unit.dim) {
            return Err(UnitError::dimension_mismatch(self.unit, rhs.unit));
        }
        if self.unit.is_affine() || rhs.unit.is_affine() {
            let diff = self.to_coherent().magnitude - rhs.to_coherent().magnitude;
            if self.unit.is_affine() {
                return Ok(Quantity {
                    magnitude: diff,
                    unit: UnitExpr::linear(1.0, self.unit.dim),
                });
            }
            return Ok(Quantity {
                magnitude: diff / self.unit.scale,
                unit: self.unit,
            });
        }
        let rhs_in_lhs = rhs.magnitude * rhs.unit.scale / self.unit.scale;
        Ok(Quantity {
            magnitude: self.magnitude - rhs_in_lhs,
            unit: self.unit,
        })
    }

    /// Convert to an equivalent representation in `target` units.
    pub fn convert_to(self, target: UnitExpr) -> Result<Self, UnitError> {
        if !self.unit.dim.approx_eq(target.dim) {
            return Err(UnitError::dimension_mismatch(self.unit, target));
        }
        let coherent = self.magnitude * self.unit.scale + self.unit.offset;
        Ok(Quantity {
            magnitude: (coherent - target.offset) / target.scale,
            unit: target,
        })
    }
}

impl std::ops::Neg for Quantity {
    type Output = Quantity;
    fn neg(self) -> Self {
        Quantity {
            magnitude: -self.magnitude,
            unit: self.unit,
        }
    }
}

impl std::ops::Mul for Quantity {
    type Output = Quantity;
    fn mul(self, rhs: Self) -> Self {
        let lhs = self.to_coherent();
        let rhs = rhs.to_coherent();
        Quantity {
            magnitude: lhs.magnitude * rhs.magnitude,
            unit: lhs.unit * rhs.unit,
        }
    }
}

impl std::ops::Div for Quantity {
    type Output = Quantity;
    fn div(self, rhs: Self) -> Self {
        let lhs = self.to_coherent();
        let rhs = rhs.to_coherent();
        Quantity {
            magnitude: lhs.magnitude / rhs.magnitude,
            unit: lhs.unit / rhs.unit,
        }
    }
}

impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let num = format_number(self.magnitude);
        if self.unit.is_scalar() {
            f.write_str(&num)
        } else {
            write!(f, "{num} {}", self.unit)
        }
    }
}

/// Format a number for display: up to 6 decimal places, trailing zeros trimmed.
pub fn format_number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    if !value.is_finite() {
        return value.to_string();
    }
    let s = format!("{value:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() {
        "0".to_string()
    } else {
        s.to_string()
    }
}

/// Errors from unit arithmetic.
#[derive(Debug, Clone, PartialEq)]
pub enum UnitError {
    DimensionMismatch {
        left: Box<UnitExpr>,
        right: Box<UnitExpr>,
    },
    UnknownUnit {
        symbol: String,
    },
}

impl UnitError {
    fn dimension_mismatch(left: UnitExpr, right: UnitExpr) -> Self {
        UnitError::DimensionMismatch {
            left: Box::new(left),
            right: Box::new(right),
        }
    }
}

impl fmt::Display for UnitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnitError::DimensionMismatch { left, right } => write!(
                f,
                "incompatible dimensions: '{}' and '{}'",
                left.dim, right.dim
            ),
            UnitError::UnknownUnit { symbol } => write!(f, "unknown unit '{symbol}'"),
        }
    }
}

impl std::error::Error for UnitError {}

/// A named unit in the registry.
#[derive(Debug, Clone)]
pub struct Unit {
    pub symbol: String,
    pub dim: Dimension,
    /// Scale relative to coherent SI base units.
    pub scale: f64,
    /// Offset for affine units (not used yet — see crate docs).
    pub offset: f64,
}

impl Unit {
    fn linear(symbol: &str, dim: Dimension, scale: f64) -> Self {
        Unit {
            symbol: symbol.to_string(),
            dim,
            scale,
            offset: 0.0,
        }
    }

    pub fn as_expr(&self) -> UnitExpr {
        UnitExpr {
            scale: self.scale,
            dim: self.dim,
            offset: self.offset,
        }
    }
}

/// A lookup table of unit symbols.
pub struct UnitRegistry {
    by_symbol: HashMap<String, Unit>,
}

impl UnitRegistry {
    /// Registry of SI base units and common derived units.
    pub fn si() -> Self {
        let mut by_symbol = HashMap::new();
        let mut add = |sym: &str, dim: Dimension, scale: f64| {
            by_symbol.insert(sym.to_string(), Unit::linear(sym, dim, scale));
        };

        // Base (coherent).
        add("m", Dimension::length(), 1.0);
        add("kg", Dimension::mass(), 1.0);
        add("s", Dimension::time(), 1.0);
        add("A", Dimension::current(), 1.0);
        add("K", Dimension::temperature(), 1.0);
        add("mol", Dimension::amount(), 1.0);
        add("cd", Dimension::luminous_intensity(), 1.0);

        // Mass / length / time prefixes.
        add("g", Dimension::mass(), 1e-3);
        add("t", Dimension::mass(), 1e3);
        add("km", Dimension::length(), 1e3);
        add("cm", Dimension::length(), 1e-2);
        add("mm", Dimension::length(), 1e-3);
        add("min", Dimension::time(), 60.0);
        add("h", Dimension::time(), 3600.0);

        // Derived.
        add("L", Dimension::volume(), 1e-3);
        add("N", Dimension::force(), 1.0);
        add("Pa", Dimension::pressure(), 1.0);
        add("kPa", Dimension::pressure(), 1e3);
        add("J", Dimension::energy(), 1.0);
        add("W", Dimension::power(), 1.0);
        add("kW", Dimension::power(), 1e3);
        add("MW", Dimension::power(), 1e6);
        add("Hz", Dimension::frequency(), 1.0);
        add("MPa", Dimension::pressure(), 1e6);
        add("GPa", Dimension::pressure(), 1e9);
        add("kJ", Dimension::energy(), 1e3);
        add("MJ", Dimension::energy(), 1e6);
        add("V", Dimension::voltage(), 1.0);
        add("Ohm", Dimension::resistance(), 1.0);

        // Affine temperatures (coherent value = magnitude * scale + offset).
        let add_affine = |sym: &str, scale: f64, offset: f64| Unit {
            symbol: sym.to_string(),
            dim: Dimension::temperature(),
            scale,
            offset,
        };
        by_symbol.insert("°C".to_string(), add_affine("°C", 1.0, 273.15));
        by_symbol.insert(
            "°F".to_string(),
            add_affine("°F", 5.0 / 9.0, 255.372_222_222_222_2),
        );
        by_symbol.insert("degC".to_string(), add_affine("°C", 1.0, 273.15));
        by_symbol.insert(
            "degF".to_string(),
            add_affine("°F", 5.0 / 9.0, 255.372_222_222_222_2),
        );

        UnitRegistry { by_symbol }
    }

    pub fn get(&self, symbol: &str) -> Option<&Unit> {
        self.by_symbol.get(symbol)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn length_unit() -> UnitExpr {
        UnitExpr {
            scale: 1.0,
            dim: Dimension::length(),
            offset: 0.0,
        }
    }

    #[test]
    fn dimension_arithmetic() {
        let len = Dimension::length();
        let time = Dimension::time();
        assert_eq!((len * len).pow(0.5), len);
        assert_eq!(len / time, Dimension([1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0]));
        assert_eq!(len.pow(1.5), Dimension([1.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));
    }

    #[test]
    fn quantity_weir_formula() {
        let mu = Quantity::scalar(0.385);
        let b = Quantity::new(12.5, length_unit());
        let g = Quantity::new(
            9.81,
            UnitExpr {
                scale: 1.0,
                dim: Dimension::length() / Dimension::time().pow(2.0),
                offset: 0.0,
            },
        );
        let h = Quantity::new(2.4, length_unit());

        let q = mu * b * (Quantity::scalar(2.0) * g).pow(0.5) * h.pow(1.5);
        assert!((q.magnitude - 79.2569).abs() < 1e-3, "Q = {}", q.magnitude);
        assert_eq!(q.unit.dim, Dimension::volume() / Dimension::time());
    }

    #[test]
    fn add_requires_matching_dimensions() {
        let a = Quantity::new(1.0, length_unit());
        let t = Quantity::new(
            2.0,
            UnitExpr {
                scale: 1.0,
                dim: Dimension::time(),
                offset: 0.0,
            },
        );
        assert!(a.checked_add(t).is_err());
        let c = Quantity::new(2.0, length_unit());
        assert_eq!(a.checked_add(c).unwrap().magnitude, 3.0);
    }

    #[test]
    fn convert_to_target_unit() {
        let q = Quantity::new(1000.0, length_unit());
        let km = UnitExpr {
            scale: 1e3,
            dim: Dimension::length(),
            offset: 0.0,
        };
        let conv = q.convert_to(km).unwrap();
        assert!((conv.magnitude - 1.0).abs() < 1e-12);
    }

    #[test]
    fn dimension_display() {
        let dim = Dimension::volume() / Dimension::time();
        assert_eq!(dim.to_string(), "m^3/s");
        assert_eq!(Dimension::length().to_string(), "m");
        assert_eq!(Dimension::SCALAR.to_string(), "");
    }

    #[test]
    fn affine_temperature_conversions() {
        let reg = UnitRegistry::si();
        let c = reg.get("°C").unwrap().as_expr();
        let f = reg.get("°F").unwrap().as_expr();
        let k = reg.get("K").unwrap().as_expr();
        let t = Quantity::new(20.0, c);
        assert_eq!(t.to_string(), "20 °C");
        let in_k = t.convert_to(k).unwrap();
        assert!((in_k.magnitude - 293.15).abs() < 1e-9);
        let in_f = t.convert_to(f).unwrap();
        assert!((in_f.magnitude - 68.0).abs() < 1e-9);
        assert_eq!(in_f.to_string(), "68 °F");
        let back = in_f.convert_to(c).unwrap();
        assert!((back.magnitude - 20.0).abs() < 1e-9);
        // Difference of two temperatures is a coherent kelvin difference.
        let d = Quantity::new(30.0, c)
            .checked_sub(Quantity::new(20.0, c))
            .unwrap();
        assert!((d.magnitude - 10.0).abs() < 1e-9);
        assert_eq!(d.unit.dim, Dimension::temperature());
        assert!(!d.unit.is_affine());
    }

    #[test]
    fn number_formatting() {
        assert_eq!(format_number(12.5), "12.5");
        assert_eq!(format_number(0.385), "0.385");
        assert_eq!(format_number(79.256904468), "79.256904");
        assert_eq!(format_number(0.0), "0");
        assert_eq!(format_number(9.81), "9.81");
    }
}
