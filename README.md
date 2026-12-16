# bitfield-decode

Decode a decimal, hex, or binary bitmask into named fields. The first field name maps to bit 0, the second to bit 1, and so on up to 64 fields.

```text
$ cargo run -- 11 --fields a,b,c,d
 0 a                on
 1 b                on
 2 c                off
 3 d                on
```

Use `--set-only` to print only active fields. Values accept `0x` and `0b` prefixes, and `cargo test` covers the parser and renderer.
