//! ```compile_fail
//! let _ = fixed::Fixed::<4>::ONE + fixed::Fixed::<2>::ONE;
//! ```
//!
//! ```compile_fail
//! let _ = fixed::Fixed::<19>::ZERO;
//! ```
//!
//! ```compile_fail
//! const PX: fixed::Fixed<4> = fixed::Fixed::lit("1.00001");
//! ```

#![forbid(unsafe_code)]

mod parse;
mod round;
#[cfg(feature = "bin_prot")]
mod wire;

use std::fmt::{self, Write};
use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};
use std::str::FromStr;

pub use parse::ParseError;
pub use round::Rounding;

pub(crate) const POW10: [i128; 39] = {
    let mut t = [1; 39];
    let mut i = 1;
    while i < t.len() {
        t[i] = t[i - 1] * 10;
        i += 1;
    }
    t
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Fixed<const D: u32>(i64);

impl<const D: u32> Fixed<D> {
    const VALID: () = assert!(D <= 18, "Fixed holds at most 18 decimals");

    pub const DECIMALS: u32 = D;
    pub const SCALE: i64 = {
        let () = Self::VALID;
        10i64.pow(D)
    };
    pub const ZERO: Self = Self::from_raw(0);
    pub const ONE: Self = Self::from_raw(Self::SCALE);
    pub const MIN: Self = Self::from_raw(i64::MIN);
    pub const MAX: Self = Self::from_raw(i64::MAX);

    pub const fn from_raw(raw: i64) -> Self {
        let () = Self::VALID;
        Self(raw)
    }

    pub const fn raw(self) -> i64 {
        self.0
    }

    const fn wrap(raw: Option<i64>) -> Option<Self> {
        match raw {
            Some(raw) => Some(Self::from_raw(raw)),
            None => None,
        }
    }

    pub const fn from_int(n: i64) -> Option<Self> {
        Self::wrap(n.checked_mul(Self::SCALE))
    }

    pub const fn lit(s: &str) -> Self {
        match parse::exact(s.as_bytes(), D) {
            Ok(raw) => Self::from_raw(raw),
            Err(ParseError::Empty) => panic!("empty Fixed literal"),
            Err(ParseError::Invalid) => panic!("Fixed literal is not a decimal number"),
            Err(ParseError::TooManyDecimals) => {
                panic!("Fixed literal has more decimals than the type holds")
            }
            Err(ParseError::OutOfRange) => {
                panic!("Fixed literal is outside the i64 range at this precision")
            }
        }
    }

    pub fn parse(s: &str) -> Result<Self, ParseError> {
        parse::exact(s.as_bytes(), D).map(Self::from_raw)
    }

    pub fn parse_exp(s: &str) -> Result<Self, ParseError> {
        parse::exact_exp(s.as_bytes(), D).map(Self::from_raw)
    }

    pub fn parse_rounded(s: &str, mode: Rounding) -> Result<Self, ParseError> {
        parse::rounded(s.as_bytes(), D, mode).map(Self::from_raw)
    }

    pub fn from_f64(x: f64, mode: Rounding) -> Option<Self> {
        if !x.is_finite() {
            return None;
        }
        let mut buf = Buf::new();
        write!(buf, "{x:e}").ok()?;
        parse::scientific(buf.as_str().as_bytes(), D, mode).map(Self::from_raw)
    }

    pub fn to_f64(self) -> f64 {
        let mut buf = Buf::new();
        write!(buf, "{self}").expect("Display of Fixed fits the buffer");
        buf.as_str()
            .parse()
            .expect("Display of Fixed is a valid f64")
    }

    pub const fn checked_add(self, rhs: Self) -> Option<Self> {
        Self::wrap(self.0.checked_add(rhs.0))
    }

    pub const fn checked_sub(self, rhs: Self) -> Option<Self> {
        Self::wrap(self.0.checked_sub(rhs.0))
    }

    pub const fn checked_neg(self) -> Option<Self> {
        Self::wrap(self.0.checked_neg())
    }

    pub const fn checked_abs(self) -> Option<Self> {
        Self::wrap(self.0.checked_abs())
    }

    pub const fn checked_mul_int(self, n: i64) -> Option<Self> {
        Self::wrap(self.0.checked_mul(n))
    }

    pub const fn signum(self) -> i64 {
        self.0.signum()
    }

    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    pub const fn is_negative(self) -> bool {
        self.0 < 0
    }

    pub const fn is_positive(self) -> bool {
        self.0 > 0
    }

    fn scaled(v: i128, from: u32, mode: Rounding) -> Option<Self> {
        let v = if from >= D {
            round::div(v, POW10[(from - D) as usize], mode)
        } else {
            v.checked_mul(POW10[(D - from) as usize])?
        };
        i64::try_from(v).ok().map(Self::from_raw)
    }

    pub fn mul<const B: u32, const C: u32>(
        self,
        rhs: Fixed<B>,
        mode: Rounding,
    ) -> Option<Fixed<C>> {
        Fixed::<C>::scaled(i128::from(self.0) * i128::from(rhs.0), D + B, mode)
    }

    pub fn div<const B: u32, const C: u32>(
        self,
        rhs: Fixed<B>,
        mode: Rounding,
    ) -> Option<Fixed<C>> {
        if rhs.0 == 0 {
            return None;
        }
        let (a, b) = (i128::from(self.0), i128::from(rhs.0));
        let q = if C + B >= D {
            round::div(a.checked_mul(POW10[(C + B - D) as usize])?, b, mode)
        } else {
            round::div(a, b * POW10[(D - C - B) as usize], mode)
        };
        i64::try_from(q).ok().map(Fixed::from_raw)
    }

    pub fn rescale<const C: u32>(self, mode: Rounding) -> Option<Fixed<C>> {
        Fixed::<C>::scaled(i128::from(self.0), D, mode)
    }

    pub fn round_to(self, tick: Self, mode: Rounding) -> Option<Self> {
        if tick.0 <= 0 {
            return None;
        }
        let tick = i128::from(tick.0);
        let v = round::div(i128::from(self.0), tick, mode) * tick;
        i64::try_from(v).ok().map(Self::from_raw)
    }

    pub const fn is_multiple_of(self, tick: Self) -> bool {
        tick.0 > 0 && self.0 % tick.0 == 0
    }
}

impl<const D: u32> fmt::Display for Fixed<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut buf = Buf::new();
        let m = self.0.unsigned_abs();
        if D == 0 {
            write!(buf, "{m}")?;
        } else {
            let scale = Self::SCALE.unsigned_abs();
            write!(buf, "{}.{:02$}", m / scale, m % scale, D as usize)?;
        }
        f.pad_integral(self.0 >= 0, "", buf.as_str())
    }
}

impl<const D: u32> fmt::Debug for Fixed<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Fixed<{D}>({self})")
    }
}

impl<const D: u32> FromStr for Fixed<D> {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, ParseError> {
        Self::parse(s)
    }
}

impl<const D: u32> Default for Fixed<D> {
    fn default() -> Self {
        Self::ZERO
    }
}

impl<const D: u32> Add for Fixed<D> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        self.checked_add(rhs).expect("Fixed add overflowed")
    }
}

impl<const D: u32> Sub for Fixed<D> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self.checked_sub(rhs).expect("Fixed sub overflowed")
    }
}

impl<const D: u32> Neg for Fixed<D> {
    type Output = Self;

    fn neg(self) -> Self {
        self.checked_neg().expect("Fixed neg overflowed")
    }
}

impl<const D: u32> Mul<i64> for Fixed<D> {
    type Output = Self;

    fn mul(self, n: i64) -> Self {
        self.checked_mul_int(n).expect("Fixed mul overflowed")
    }
}

impl<const D: u32> AddAssign for Fixed<D> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl<const D: u32> SubAssign for Fixed<D> {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl<const D: u32> Sum for Fixed<D> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Add::add)
    }
}

struct Buf {
    bytes: [u8; 32],
    len: usize,
}

impl Buf {
    fn new() -> Self {
        Self {
            bytes: [0; 32],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).expect("Buf holds whole str writes")
    }
}

impl Write for Buf {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.len + s.len();
        self.bytes
            .get_mut(self.len..end)
            .ok_or(fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}
