# Move to bin_prot v0.3.0

- STATUS: CLOSED
- PRIORITY: 80
- TAGS: release

v0.2.0 derives BinShape, so every hand-written BinIo type needs a
hand-written BinShape.

0.2.0: pinned to bin_prot v0.3.0. Shape is int64 annotated "fixed<D>";
digests for D = 0, 2, 9, 18 pinned against the reference.
