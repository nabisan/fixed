#![cfg(feature = "bin_prot")]

use bin_prot::{BinIo, ReadError, digest, from_slice, to_vec};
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

#[test]
fn digest_carries_the_decimals() {
    assert_eq!(
        digest::<Fixed<0>>().to_string(),
        "353fd1bccbbaf1dd7eca839d19d526a2"
    );
    assert_eq!(
        digest::<Fixed<2>>().to_string(),
        "fb48c25d8a01474923e4e91368844cd2"
    );
    assert_eq!(
        digest::<Fixed<9>>().to_string(),
        "6d43e41aa319faf0bcf900e4b1a696a0"
    );
    assert_eq!(
        digest::<Fixed<18>>().to_string(),
        "78ba99e573aafba7bf4e6585b99426c3"
    );
}
