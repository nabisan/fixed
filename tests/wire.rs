#![cfg(feature = "bin_prot")]

use bin_prot::{BinIo, ReadError, from_slice, to_vec};
use fixed::Fixed;

#[derive(BinIo, Debug, PartialEq)]
struct Quote {
    bid: Fixed<9>,
    ask: Fixed<9>,
    size: Fixed<0>,
}

#[test]
fn encodes_as_the_raw_i64() {
    for raw in [
        0,
        1,
        -1,
        127,
        128,
        -129,
        101_250_000_000,
        i64::MIN,
        i64::MAX,
    ] {
        let x = Fixed::<9>::from_raw(raw);
        assert_eq!(to_vec(&x), to_vec(&raw));
        assert_eq!(from_slice::<Fixed<9>>(&to_vec(&x)), Ok(x));
    }
    assert_eq!(to_vec(&Fixed::<2>::lit("1.27")), [127]);
}

#[test]
fn composes_in_derived_types() {
    let q = Quote {
        bid: Fixed::lit("101.25"),
        ask: Fixed::lit("101.26"),
        size: Fixed::lit("300"),
    };
    let bytes = to_vec(&q);
    assert_eq!(from_slice::<Quote>(&bytes), Ok(q));
    assert_eq!(
        from_slice::<Quote>(&bytes[..bytes.len() - 1]),
        Err(ReadError::Short)
    );
}
