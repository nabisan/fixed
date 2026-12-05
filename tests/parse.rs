use fixed::{Fixed, ParseError, Rounding};

#[test]
fn grammar() {
    let cases: &[(&str, Result<i64, ParseError>)] = &[
        ("101.25", Ok(1_012_500)),
        ("101.25000000", Ok(1_012_500)),
        ("+1", Ok(10_000)),
        ("-0", Ok(0)),
        ("-0.0001", Ok(-1)),
        ("007", Ok(70_000)),
        ("922337203685477.5807", Ok(i64::MAX)),
        ("-922337203685477.5808", Ok(i64::MIN)),
        ("922337203685477.5808", Err(ParseError::OutOfRange)),
        ("-922337203685477.5809", Err(ParseError::OutOfRange)),
        ("101.25001", Err(ParseError::TooManyDecimals)),
        ("0.00005", Err(ParseError::TooManyDecimals)),
        ("", Err(ParseError::Empty)),
        ("+", Err(ParseError::Invalid)),
        ("-", Err(ParseError::Invalid)),
        (".", Err(ParseError::Invalid)),
        ("1.", Err(ParseError::Invalid)),
        (".5", Err(ParseError::Invalid)),
        ("1e3", Err(ParseError::Invalid)),
        (" 1", Err(ParseError::Invalid)),
        ("1 ", Err(ParseError::Invalid)),
        ("1_0", Err(ParseError::Invalid)),
        ("1.2.3", Err(ParseError::Invalid)),
        ("--1", Err(ParseError::Invalid)),
        ("+-1", Err(ParseError::Invalid)),
        ("0x10", Err(ParseError::Invalid)),
        ("1.-5", Err(ParseError::Invalid)),
        ("١", Err(ParseError::Invalid)),
    ];
    for &(s, want) in cases {
        assert_eq!(Fixed::<4>::parse(s).map(Fixed::raw), want, "{s:?}");
    }
}

#[test]
fn long_inputs() {
    let digits = "1".repeat(100);
    assert_eq!(Fixed::<4>::parse(&digits), Err(ParseError::OutOfRange));
    let zeros = format!("1.{}", "0".repeat(100));
    assert_eq!(Fixed::<4>::parse(&zeros), Ok(Fixed::ONE));
    let tail = format!("1.{}1", "0".repeat(100));
    assert_eq!(Fixed::<4>::parse(&tail), Err(ParseError::TooManyDecimals));
    assert_eq!(
        Fixed::<4>::parse_rounded(&tail, Rounding::Up),
        Ok(Fixed::from_raw(10_001))
    );
}

#[test]
fn edges_of_precision() {
    assert_eq!(Fixed::<18>::parse("-9.223372036854775808"), Ok(Fixed::MIN));
    assert_eq!(Fixed::<18>::parse("9.223372036854775807"), Ok(Fixed::MAX));
    assert_eq!(Fixed::<18>::parse("10"), Err(ParseError::OutOfRange));
    assert_eq!(Fixed::<0>::parse("12.000"), Ok(Fixed::from_raw(12)));
    assert_eq!(Fixed::<0>::parse("12.5"), Err(ParseError::TooManyDecimals));
    assert_eq!(Fixed::<0>::parse("-9223372036854775808"), Ok(Fixed::MIN));
}

#[test]
fn rounded_at_the_edge() {
    assert_eq!(
        Fixed::<4>::parse_rounded("922337203685477.58075", Rounding::Down),
        Ok(Fixed::MAX)
    );
    assert_eq!(
        Fixed::<4>::parse_rounded("922337203685477.58075", Rounding::Up),
        Err(ParseError::OutOfRange)
    );
    assert_eq!(
        Fixed::<4>::parse_rounded("-922337203685477.58085", Rounding::Up),
        Ok(Fixed::MIN)
    );
    assert_eq!(
        Fixed::<4>::parse_rounded("-0.00001", Rounding::Down),
        Ok(Fixed::from_raw(-1))
    );
    assert_eq!(
        Fixed::<4>::parse_rounded("-0.00001", Rounding::Up),
        Ok(Fixed::ZERO)
    );
}

#[test]
fn rounding_table() {
    use Rounding::{Bankers, Down, Nearest, Up, Zero};
    let modes = [Down, Up, Zero, Nearest, Bankers];
    let table: &[(&str, [i64; 5])] = &[
        ("0.5", [0, 1, 0, 1, 0]),
        ("-0.5", [-1, 0, 0, 0, 0]),
        ("1.5", [1, 2, 1, 2, 2]),
        ("-1.5", [-2, -1, -1, -1, -2]),
        ("2.5", [2, 3, 2, 3, 2]),
        ("-2.5", [-3, -2, -2, -2, -2]),
        ("1.4", [1, 2, 1, 1, 1]),
        ("-1.4", [-2, -1, -1, -1, -1]),
        ("1.6", [1, 2, 1, 2, 2]),
        ("-1.6", [-2, -1, -1, -2, -2]),
        ("1.50001", [1, 2, 1, 2, 2]),
        ("-1.49999", [-2, -1, -1, -1, -1]),
    ];
    for &(s, want) in table {
        for (mode, want) in modes.into_iter().zip(want) {
            let parsed = Fixed::<0>::parse_rounded(s, mode).map(Fixed::raw);
            assert_eq!(parsed, Ok(want), "parse {s} {mode:?}");
            let scaled = Fixed::<5>::parse(s)
                .ok()
                .and_then(|x| x.rescale::<0>(mode))
                .map(Fixed::raw);
            assert_eq!(scaled, Some(want), "rescale {s} {mode:?}");
        }
    }
}

#[test]
fn from_str_and_error_text() {
    assert_eq!("1.5".parse::<Fixed<2>>(), Ok(Fixed::from_raw(150)));
    assert_eq!(
        ParseError::TooManyDecimals.to_string(),
        "more decimals than the type holds"
    );
}
