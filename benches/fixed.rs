use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;

use fixed::{Fixed, Rounding};

fn report(name: &str, calls: u32, mut call: impl FnMut(u32)) {
    let start = Instant::now();
    for i in 0..calls {
        call(black_box(i));
    }
    let tenths = start.elapsed().as_nanos() * 10 / u128::from(calls);
    println!("{name:<24} {:>5}.{} ns/call", tenths / 10, tenths % 10);
}

fn main() {
    const CALLS: u32 = 10_000_000;
    let px = Fixed::<9>::lit("101.25");
    let qty = Fixed::<9>::lit("3.5");
    let mut text = String::with_capacity(64);
    report("add", CALLS, |i| {
        black_box(black_box(px) + Fixed::from_raw(i64::from(i)));
    });
    report("mul 9 * 9 -> 2", CALLS, |i| {
        let qty = Fixed::<9>::from_raw(qty.raw() + i64::from(i));
        black_box(black_box(px).mul::<9, 2>(qty, Rounding::Nearest));
    });
    report("div 9 / 9 -> 9", CALLS, |i| {
        let qty = Fixed::<9>::from_raw(qty.raw() + i64::from(i));
        black_box(black_box(px).div::<9, 9>(qty, Rounding::Nearest));
    });
    report("parse", CALLS, |_| {
        black_box(Fixed::<9>::parse(black_box("101.250000125")).ok());
    });
    report("display", CALLS, |i| {
        text.clear();
        write!(text, "{}", Fixed::<9>::from_raw(px.raw() + i64::from(i))).expect("write");
        black_box(&text);
    });
    report("from_f64", CALLS, |i| {
        black_box(Fixed::<9>::from_f64(
            101.25 + f64::from(i),
            Rounding::Nearest,
        ));
    });
}
