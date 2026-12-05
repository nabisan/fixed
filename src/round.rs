#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rounding {
    Down,
    Up,
    Zero,
    Nearest,
    Bankers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tail {
    Zero,
    BelowHalf,
    Half,
    AboveHalf,
}

impl Rounding {
    pub(crate) fn away_from_zero(self, negative: bool, tail: Tail, odd: bool) -> bool {
        match (self, tail) {
            (_, Tail::Zero)
            | (Rounding::Zero, _)
            | (Rounding::Nearest | Rounding::Bankers, Tail::BelowHalf) => false,
            (Rounding::Down, _) => negative,
            (Rounding::Up, _) | (Rounding::Nearest, Tail::Half) => !negative,
            (Rounding::Nearest | Rounding::Bankers, Tail::AboveHalf) => true,
            (Rounding::Bankers, Tail::Half) => odd,
        }
    }
}

pub(crate) fn div(n: i128, d: i128, mode: Rounding) -> i128 {
    let (n, d) = if d < 0 { (-n, -d) } else { (n, d) };
    let (q, r) = (n / d, (n % d).abs());
    let tail = if r == 0 {
        Tail::Zero
    } else {
        match r.cmp(&(d - r)) {
            std::cmp::Ordering::Less => Tail::BelowHalf,
            std::cmp::Ordering::Equal => Tail::Half,
            std::cmp::Ordering::Greater => Tail::AboveHalf,
        }
    };
    if mode.away_from_zero(n < 0, tail, q % 2 != 0) {
        q + n.signum()
    } else {
        q
    }
}
