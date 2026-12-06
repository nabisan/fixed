use std::error::Error;
use std::fmt;

use crate::POW10;
use crate::round::{self, Rounding, Tail};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParseError {
    Empty,
    Invalid,
    TooManyDecimals,
    OutOfRange,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ParseError::Empty => "empty string",
            ParseError::Invalid => "not a decimal number",
            ParseError::TooManyDecimals => "more decimals than the type holds",
            ParseError::OutOfRange => "outside the i64 range at this precision",
        })
    }
}

impl Error for ParseError {}

const LIMIT: u64 = 1 << 63;

pub(crate) struct Scan {
    pub(crate) negative: bool,
    pub(crate) magnitude: u64,
    pub(crate) tail: Tail,
}

const fn push(magnitude: u64, digit: u8) -> Result<u64, ParseError> {
    match magnitude.checked_mul(10) {
        Some(m) => match m.checked_add(digit as u64) {
            Some(m) if m <= LIMIT => Ok(m),
            _ => Err(ParseError::OutOfRange),
        },
        None => Err(ParseError::OutOfRange),
    }
}

pub(crate) const fn scan(s: &[u8], decimals: u32) -> Result<Scan, ParseError> {
    if s.is_empty() {
        return Err(ParseError::Empty);
    }
    let negative = s[0] == b'-';
    let mut i = if negative || s[0] == b'+' { 1 } else { 0 };
    let start = i;
    let mut magnitude = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        magnitude = match push(magnitude, s[i] - b'0') {
            Ok(m) => m,
            Err(e) => return Err(e),
        };
        i += 1;
    }
    if i == start {
        return Err(ParseError::Invalid);
    }
    let mut kept = 0;
    let mut first = 0;
    let mut sticky = false;
    if i < s.len() {
        if s[i] != b'.' || i + 1 == s.len() {
            return Err(ParseError::Invalid);
        }
        i += 1;
        while i < s.len() {
            if !s[i].is_ascii_digit() {
                return Err(ParseError::Invalid);
            }
            let digit = s[i] - b'0';
            if kept < decimals {
                magnitude = match push(magnitude, digit) {
                    Ok(m) => m,
                    Err(e) => return Err(e),
                };
            } else if kept == decimals {
                first = digit;
            } else {
                sticky |= digit != 0;
            }
            kept += 1;
            i += 1;
        }
    }
    while kept < decimals {
        magnitude = match push(magnitude, 0) {
            Ok(m) => m,
            Err(e) => return Err(e),
        };
        kept += 1;
    }
    let tail = match (first, sticky) {
        (0, false) => Tail::Zero,
        (0..5, _) => Tail::BelowHalf,
        (5, false) => Tail::Half,
        _ => Tail::AboveHalf,
    };
    Ok(Scan {
        negative,
        magnitude,
        tail,
    })
}

const fn signed(negative: bool, magnitude: u64) -> Result<i64, ParseError> {
    if negative {
        if magnitude > LIMIT {
            return Err(ParseError::OutOfRange);
        }
        Ok(magnitude.cast_signed().wrapping_neg())
    } else {
        if magnitude >= LIMIT {
            return Err(ParseError::OutOfRange);
        }
        Ok(magnitude.cast_signed())
    }
}

pub(crate) const fn exact(s: &[u8], decimals: u32) -> Result<i64, ParseError> {
    match scan(s, decimals) {
        Ok(Scan {
            negative,
            magnitude,
            tail: Tail::Zero,
        }) => signed(negative, magnitude),
        Ok(_) => Err(ParseError::TooManyDecimals),
        Err(e) => Err(e),
    }
}

pub(crate) fn rounded(s: &[u8], decimals: u32, mode: Rounding) -> Result<i64, ParseError> {
    let Scan {
        negative,
        magnitude,
        tail,
    } = scan(s, decimals)?;
    let away = mode.away_from_zero(negative, tail, magnitude % 2 != 0);
    signed(negative, magnitude + u64::from(away))
}

fn digits(s: &[u8]) -> usize {
    s.iter().take_while(|c| c.is_ascii_digit()).count()
}

pub(crate) fn exact_exp(s: &[u8], decimals: u32) -> Result<i64, ParseError> {
    if s.is_empty() {
        return Err(ParseError::Empty);
    }
    let negative = s[0] == b'-';
    let s = if negative || s[0] == b'+' { &s[1..] } else { s };
    let int = digits(s);
    if int == 0 {
        return Err(ParseError::Invalid);
    }
    let mut rest = &s[int..];
    let mut frac: &[u8] = &[];
    if let Some((b'.', tail)) = rest.split_first() {
        let n = digits(tail);
        if n == 0 {
            return Err(ParseError::Invalid);
        }
        (frac, rest) = tail.split_at(n);
    }
    let mut exponent: i64 = 0;
    if let Some((b'e' | b'E', tail)) = rest.split_first() {
        let (minus, tail) = match tail.split_first() {
            Some((b'-', t)) => (true, t),
            Some((b'+', t)) => (false, t),
            _ => (false, tail),
        };
        let n = digits(tail);
        if n == 0 || n != tail.len() {
            return Err(ParseError::Invalid);
        }
        // Saturate: any exponent past 10^6 already decides the outcome.
        for &c in tail {
            exponent = (exponent * 10 + i64::from(c - b'0')).min(1_000_000);
        }
        if minus {
            exponent = -exponent;
        }
        rest = &[];
    }
    if !rest.is_empty() {
        return Err(ParseError::Invalid);
    }
    let len = |n: usize| i64::try_from(n).expect("input length fits i64");
    let width = len(int) + exponent + i64::from(decimals);
    let kept = usize::try_from(width.clamp(0, len(int + frac.len()))).expect("clamped");
    let (ki, kf) = (kept.min(int), kept.saturating_sub(int));
    if s[ki..int].iter().chain(&frac[kf..]).any(|&c| c != b'0') {
        return Err(ParseError::TooManyDecimals);
    }
    let mut magnitude: u64 = 0;
    // 18 digits stay below 2^63, so the checks wait until past that.
    for &c in s[..ki].iter().chain(&frac[..kf]) {
        magnitude = if magnitude < 100_000_000_000_000_000 {
            magnitude * 10 + u64::from(c - b'0')
        } else {
            push(magnitude, c - b'0')?
        };
    }
    if magnitude != 0 {
        for _ in len(kept)..width {
            magnitude = push(magnitude, 0)?;
        }
    }
    signed(negative, magnitude)
}

pub(crate) fn scientific(s: &[u8], decimals: u32, mode: Rounding) -> Option<i64> {
    let (negative, s) = match s.split_first() {
        Some((b'-', rest)) => (true, rest),
        _ => (false, s),
    };
    let e = s.iter().position(|&c| c == b'e')?;
    let exponent: i64 = std::str::from_utf8(&s[e + 1..]).ok()?.parse().ok()?;
    let mut mantissa: i128 = 0;
    let mut fraction_digits = 0;
    let mut seen_point = false;
    for &c in &s[..e] {
        if c == b'.' {
            seen_point = true;
        } else {
            mantissa = mantissa * 10 + i128::from(c - b'0');
            fraction_digits += i64::from(seen_point);
        }
    }
    if negative {
        mantissa = -mantissa;
    }
    let shift = exponent - fraction_digits + i64::from(decimals);
    let raw = match usize::try_from(shift) {
        Ok(up) => mantissa.checked_mul(*POW10.get(up)?)?,
        Err(_) => match POW10.get(usize::try_from(-shift).ok()?) {
            Some(&down) => round::div(mantissa, down, mode),
            None => round::div(mantissa.signum(), POW10[38], mode),
        },
    };
    i64::try_from(raw).ok()
}
