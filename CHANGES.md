## Release v0.3.0

- `parse_exp`: exact parse that also takes an exponent, `1.0e3`,
  `8.0085e6`, `-9.6e-3`. Same errors as `parse`; digits past the precision
  must be zero.

## Release v0.2.0

- `BinIo` and `BinShape` for `Fixed<D>` behind feature `bin_prot`, on
  bin_prot v0.3.0. Encoded as the raw i64; the shape is `int64` annotated
  `fixed<D>`, so peers disagreeing on decimals fail the digest check.

## Release v0.1.0

- Initial release: `Fixed<D>(i64)` with D decimals in the type. `parse`,
  `parse_rounded`, `mul`, `div`, `rescale`, `round_to`, `from_f`, `to_f`.
