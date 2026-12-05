use fixed::{Fixed, Rounding};

#[test]
fn layout() {
    assert_eq!(size_of::<Fixed<9>>(), 8);
    assert_eq!(size_of::<Option<Fixed<9>>>(), 16);
    assert_eq!(Fixed::<4>::SCALE, 10_000);
    assert_eq!(Fixed::<18>::SCALE, 1_000_000_000_000_000_000);
    assert_eq!(Fixed::<0>::ONE.raw(), 1);
    assert_eq!(Fixed::<4>::default(), Fixed::ZERO);
}

#[test]
fn display() {
    let cases: &[(i64, &str)] = &[
        (1_012_500, "101.2500"),
        (-1, "-0.0001"),
        (0, "0.0000"),
        (i64::MAX, "922337203685477.5807"),
        (i64::MIN, "-922337203685477.5808"),
    ];
    for &(raw, want) in cases {
        assert_eq!(Fixed::<4>::from_raw(raw).to_string(), want);
    }
    assert_eq!(Fixed::<0>::from_raw(-12).to_string(), "-12");
    assert_eq!(Fixed::<18>::MIN.to_string(), "-9.223372036854775808");
    assert_eq!(
        format!("{:?}", Fixed::<4>::lit("101.25")),
        "Fixed<4>(101.2500)"
    );
    assert_eq!(format!("{:>9}", Fixed::<2>::lit("-1.5")), "    -1.50");
    assert_eq!(format!("{:<7}|", Fixed::<2>::lit("1.5")), "1.50   |");
    assert_eq!(format!("{:+}", Fixed::<2>::lit("1.5")), "+1.50");
    assert_eq!(format!("{:08}", Fixed::<2>::lit("-1.5")), "-0001.50");
}

#[test]
fn display_round_trips() {
    fn check<const D: u32>(raws: &[i64]) {
        for &raw in raws {
            let x = Fixed::<D>::from_raw(raw);
            assert_eq!(x.to_string().parse(), Ok(x), "{raw}");
        }
    }
    let mut raws = vec![0, 1, -1, i64::MIN, i64::MAX, 10, -10];
    let mut z: u64 = 1;
    for _ in 0..10_000 {
        z ^= z << 13;
        z ^= z >> 7;
        z ^= z << 17;
        raws.push((z.cast_signed()) >> (z % 64));
    }
    check::<0>(&raws);
    check::<2>(&raws);
    check::<4>(&raws);
    check::<9>(&raws);
    check::<18>(&raws);
}

#[test]
fn literals() {
    const TICK: Fixed<4> = Fixed::lit("0.0005");
    assert_eq!(TICK.raw(), 5);
    assert_eq!(Fixed::<4>::lit("-0").raw(), 0);
    assert_eq!(Fixed::<9>::from_int(3), Some(Fixed::lit("3")));
    assert_eq!(Fixed::<1>::from_int(i64::MAX), None);
}

#[test]
fn checked_edges() {
    let max = Fixed::<4>::MAX;
    assert_eq!(max.checked_add(Fixed::from_raw(1)), None);
    assert_eq!(Fixed::<4>::MIN.checked_sub(Fixed::from_raw(1)), None);
    assert_eq!(Fixed::<4>::MIN.checked_neg(), None);
    assert_eq!(Fixed::<4>::MIN.checked_abs(), None);
    assert_eq!(max.checked_mul_int(2), None);
    assert_eq!(
        Fixed::<4>::lit("-2.5").checked_abs(),
        Some(Fixed::lit("2.5"))
    );
    assert_eq!(Fixed::<4>::lit("-2.5").signum(), -1);
    assert!(Fixed::<4>::ZERO.is_zero());
    assert!(Fixed::<4>::lit("-0.0001").is_negative());
    assert!(Fixed::<4>::lit("0.0001").is_positive());
}

#[test]
fn operators() {
    let mut x = Fixed::<2>::lit("1.25");
    x += Fixed::lit("0.75");
    assert_eq!(x, Fixed::lit("2"));
    x -= Fixed::lit("3");
    assert_eq!(x, Fixed::lit("-1"));
    assert_eq!(-x * 3, Fixed::lit("3"));
    let total: Fixed<2> = [Fixed::lit("0.1"), Fixed::lit("0.2"), Fixed::lit("0.3")]
        .into_iter()
        .sum();
    assert_eq!(total, Fixed::lit("0.6"));
}

#[test]
#[should_panic(expected = "Fixed add overflowed")]
fn operator_overflow_panics() {
    let _ = Fixed::<4>::MAX + Fixed::from_raw(1);
}

#[test]
#[should_panic(expected = "Fixed neg overflowed")]
fn negating_min_panics() {
    let _ = -Fixed::<4>::MIN;
}

#[test]
fn notional() {
    let px = Fixed::<9>::lit("101.25");
    let qty = Fixed::<9>::lit("3");
    assert_eq!(
        px.mul::<9, 2>(qty, Rounding::Nearest),
        Some(Fixed::lit("303.75"))
    );
    let px = Fixed::<9>::lit("50000");
    let qty = Fixed::<9>::lit("1000000");
    assert_eq!(px.mul::<9, 9>(qty, Rounding::Nearest), None);
    assert_eq!(
        px.mul::<9, 2>(qty, Rounding::Nearest),
        Some(Fixed::lit("50000000000"))
    );
    let third = Fixed::<9>::ONE.div::<9, 9>(Fixed::lit("3"), Rounding::Nearest);
    assert_eq!(third, Some(Fixed::lit("0.333333333")));
    assert_eq!(
        Fixed::<9>::ONE.div::<9, 9>(Fixed::ZERO, Rounding::Nearest),
        None
    );
    assert_eq!(
        Fixed::<0>::MIN.div::<0, 0>(Fixed::lit("-1"), Rounding::Nearest),
        None
    );
}

#[test]
fn ticks() {
    let tick = Fixed::<4>::lit("0.0005");
    let px = Fixed::<4>::lit("101.2512");
    assert_eq!(
        px.round_to(tick, Rounding::Nearest),
        Some(Fixed::lit("101.2510"))
    );
    assert_eq!(
        px.round_to(tick, Rounding::Up),
        Some(Fixed::lit("101.2515"))
    );
    assert_eq!(
        px.round_to(tick, Rounding::Down),
        Some(Fixed::lit("101.2510"))
    );
    assert!(!px.is_multiple_of(tick));
    assert!(Fixed::<4>::lit("101.2510").is_multiple_of(tick));

    let half = Fixed::<4>::lit("0.5");
    let tie = Fixed::<4>::lit("1.25");
    assert_eq!(
        tie.round_to(half, Rounding::Nearest),
        Some(Fixed::lit("1.5"))
    );
    assert_eq!(tie.round_to(half, Rounding::Bankers), Some(Fixed::lit("1")));
    assert_eq!(
        (-tie).round_to(half, Rounding::Nearest),
        Some(Fixed::lit("-1"))
    );
    assert_eq!(
        (-tie).round_to(half, Rounding::Down),
        Some(Fixed::lit("-1.5"))
    );

    assert_eq!(px.round_to(Fixed::ZERO, Rounding::Nearest), None);
    assert_eq!(px.round_to(-tick, Rounding::Nearest), None);
    assert!(!px.is_multiple_of(Fixed::ZERO));
    assert_eq!(Fixed::<4>::MAX.round_to(half, Rounding::Up), None);
}

#[test]
fn floats() {
    use Rounding::{Bankers, Down, Nearest, Up};
    assert_eq!(Fixed::<9>::from_f64(0.1, Nearest), Some(Fixed::lit("0.1")));
    assert_eq!(Fixed::<9>::from_f64(0.3, Nearest), Some(Fixed::lit("0.3")));
    assert_eq!(
        Fixed::<9>::from_f64(0.1 + 0.2, Nearest),
        Some(Fixed::lit("0.3"))
    );
    assert_eq!(
        Fixed::<4>::from_f64(1.234_567_89, Nearest),
        Some(Fixed::lit("1.2346"))
    );
    assert_eq!(
        Fixed::<2>::from_f64(0.125, Nearest),
        Some(Fixed::lit("0.13"))
    );
    assert_eq!(
        Fixed::<2>::from_f64(0.125, Bankers),
        Some(Fixed::lit("0.12"))
    );
    assert_eq!(Fixed::<9>::from_f64(1e-300, Nearest), Some(Fixed::ZERO));
    assert_eq!(Fixed::<9>::from_f64(1e-300, Up), Some(Fixed::from_raw(1)));
    assert_eq!(Fixed::<9>::from_f64(1e-300, Down), Some(Fixed::ZERO));
    assert_eq!(
        Fixed::<9>::from_f64(-1e-300, Down),
        Some(Fixed::from_raw(-1))
    );
    assert_eq!(
        Fixed::<9>::from_f64(f64::MIN_POSITIVE / 1e10, Up),
        Some(Fixed::from_raw(1))
    );
    assert_eq!(
        Fixed::<0>::from_f64(9.2e18, Nearest),
        Some(Fixed::from_raw(9_200_000_000_000_000_000))
    );
    assert_eq!(Fixed::<1>::from_f64(9.2e18, Nearest), None);
    assert_eq!(Fixed::<0>::from_f64(1e300, Nearest), None);
    assert_eq!(Fixed::<9>::from_f64(f64::NAN, Nearest), None);
    assert_eq!(Fixed::<9>::from_f64(f64::INFINITY, Nearest), None);
    assert_eq!(Fixed::<9>::from_f64(f64::NEG_INFINITY, Nearest), None);
    assert_eq!(Fixed::<9>::from_f64(-0.0, Nearest), Some(Fixed::ZERO));

    for (x, s) in [
        (Fixed::<9>::lit("0.1").to_f64(), "0.1"),
        (Fixed::<4>::MAX.to_f64(), "922337203685477.5807"),
        (Fixed::<18>::MIN.to_f64(), "-9.223372036854775808"),
    ] {
        assert_eq!(Some(x.to_bits()), s.parse::<f64>().ok().map(f64::to_bits));
    }
}
