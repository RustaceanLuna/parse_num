# parse_num

[![Crates.io](https://img.shields.io/crates/v/parse_num.svg)](https://crates.io/crates/parse_num)
[![Docs.rs](https://docs.rs/parse_num/badge.svg)](https://docs.rs/parse_num)
[![Ask DeepWiki](https://deepwiki.com/badge.svg)](https://deepwiki.com/RustaceanLuna/parse_num)

A high throughput, `no_std` byte slice integer parser using SWAR and SIMD

## Example
```rust
use parse_num::{ParseIntError, ParseInt, ParsePos, ParseNeg};

assert_eq!(i32::parse::<10>(b"0001234"), Ok(1234));
assert_eq!(i128::parse::<16>(b"-0000000000000000000000000000000fF"), Ok(-255));
assert_eq!(i16::parse::<2>(b"+1010"), Ok(0b1010));
assert_eq!(u8::parse::<36>(b""), Err(ParseIntError::Empty));
assert_eq!(u32::parse::<10>(b"02O26"), Err(ParseIntError::InvalidDigit { valid_up_to: 2 }));
```

## Features
- **Input validation**: failing parses (invalid characters, integer overflow, ...) will return `Err(ParseIntError)` instead of producing incorrect integers.
- **Vectorization**: SWAR and SIMD is used heavily across the library for high throughput. Currently, supported SIMD backends are SSE2 and SSE4.1. (TBA: AVX2, NEON)
- **Different integer bases**: the functions accept any base in `2..=36` instead of just decimal.

## Testing
Run tests with `cargo test --all-features`. The tests include doctests and integration tests.

To fuzz, make sure you have [`cargo-fuzz`](https://crates.io/crates/cargo-fuzz) and a nightly toolchain installed.

List available fuzz targets with
```sh
cargo +nightly fuzz list
```

Run a single fuzz target with
```sh
cargo +nightly fuzz run <target_name>
```

## Benchmarks
TBA; public benchmarks are planned but not implemented yet

## License
`parse_num` is dual licensed under the [MIT](https://opensource.org/license/MIT) and [Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0.txt) license, at your option.
