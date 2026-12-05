use fixed::{Fixed, Rounding};

const MODES: [Rounding; 5] = [
    Rounding::Down,
    Rounding::Up,
    Rounding::Zero,
    Rounding::Nearest,
    Rounding::Bankers,
];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn raw(&mut self) -> i64 {
        let v = self.next().cast_signed();
        match self.next() % 4 {
            0 => v,
            1 => v >> (self.next() % 63),
            2 => v % 1_000_000,
            _ => [0, 1, -1, i64::MIN, i64::MAX, 10_000, -10_000, 5, -5][(self.next() % 9) as usize],
        }
    }
}

fn floor_div(n: i128, d: i128, mode: Rounding) -> i128 {
    let (n, d) = if d < 0 { (-n, -d) } else { (n, d) };
    let lo = n.div_euclid(d);
    let rem = n.rem_euclid(d);
    if rem == 0 {
        return lo;
    }
    let up = match mode {
        Rounding::Down => false,
        Rounding::Up => true,
        Rounding::Zero => n < 0,
        Rounding::Nearest => 2 * rem >= d,
        Rounding::Bankers => 2 * rem > d || (2 * rem == d && lo % 2 != 0),
    };
    lo + i128::from(up)
}

fn pow10(e: u32) -> i128 {
    10i128.pow(e)
}

fn scaled(v: i128, from: u32, to: u32, mode: Rounding) -> Option<i64> {
    let v = if from >= to {
        floor_div(v, pow10(from - to), mode)
    } else {
        v.checked_mul(pow10(to - from))?
    };
    i64::try_from(v).ok()
}

fn quotient(num: i64, den: i64, [a, b, c]: [u32; 3], mode: Rounding) -> Option<i64> {
    if den == 0 {
        return None;
    }
    let (num, den) = (i128::from(num), i128::from(den));
    let q = if c + b >= a {
        floor_div(num.checked_mul(pow10(c + b - a))?, den, mode)
    } else {
        floor_div(num, den * pow10(a - c - b), mode)
    };
    i64::try_from(q).ok()
}

macro_rules! against_oracle {
    ($name:ident, $d:literal, $b:literal, $c:literal) => {
        #[test]
        fn $name() {
            let mut rng = Rng($d * 1000 + $b * 100 + $c);
            for _ in 0..20_000 {
                let (a, b) = (rng.raw(), rng.raw());
                let (x, y) = (Fixed::<$d>::from_raw(a), Fixed::<$b>::from_raw(b));
                for mode in MODES {
                    let product = i128::from(a) * i128::from(b);
                    assert_eq!(
                        x.mul::<$b, $c>(y, mode).map(Fixed::raw),
                        scaled(product, $d + $b, $c, mode),
                        "{x:?} * {y:?} {mode:?}"
                    );
                    assert_eq!(
                        x.div::<$b, $c>(y, mode).map(Fixed::raw),
                        quotient(a, b, [$d, $b, $c], mode),
                        "{x:?} / {y:?} {mode:?}"
                    );
                    assert_eq!(
                        x.rescale::<$c>(mode).map(Fixed::raw),
                        scaled(i128::from(a), $d, $c, mode),
                        "{x:?} rescale {mode:?}"
                    );
                }
                assert_eq!(
                    Fixed::<$d>::from_raw(b).checked_add(x).map(Fixed::raw),
                    a.checked_add(b)
                );
                assert_eq!(
                    x.checked_sub(Fixed::from_raw(b)).map(Fixed::raw),
                    a.checked_sub(b)
                );
            }
        }
    };
}

against_oracle!(d9_b9_c2, 9, 9, 2);
against_oracle!(d9_b9_c9, 9, 9, 9);
against_oracle!(d4_b2_c4, 4, 2, 4);
against_oracle!(d2_b2_c8, 2, 2, 8);
against_oracle!(d0_b18_c18, 0, 18, 18);
against_oracle!(d18_b0_c0, 18, 0, 0);
against_oracle!(d18_b18_c18, 18, 18, 18);
against_oracle!(d0_b0_c0, 0, 0, 0);

#[test]
fn round_to_against_oracle() {
    let mut rng = Rng(7);
    for _ in 0..50_000 {
        let (a, t) = (rng.raw(), rng.raw());
        let (x, tick) = (Fixed::<4>::from_raw(a), Fixed::<4>::from_raw(t));
        for mode in MODES {
            let want = if t <= 0 {
                None
            } else {
                let t = i128::from(t);
                i64::try_from(floor_div(i128::from(a), t, mode) * t).ok()
            };
            assert_eq!(
                x.round_to(tick, mode).map(Fixed::raw),
                want,
                "{x:?} to {tick:?} {mode:?}"
            );
        }
        assert_eq!(x.is_multiple_of(tick), t > 0 && a % t == 0);
    }
}
