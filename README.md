# abi-decode-rs

`abi-decode-rs` is a small Rust CLI that turns static Ethereum ABI return data into readable values. It is meant for learning how ABI words are laid out and for quick checks when you have a hex blob and a type list.

## Quick start

```console
$ cargo run -- uint256,address 0x000000000000000000000000000000000000000000000000000000000000002a0000000000000000000000001234567890abcdef1234567890abcdef12345678
42
0x1234567890abcdef1234567890abcdef12345678
```

The first argument is a comma-separated list of static types. The second is the return data as hex, with or without a `0x` prefix.

## How it works

ABI return data for static types is a sequence of 32-byte words. The decoder:

- parses the type list from left to right
- checks that the hex payload contains exactly one word per type
- decodes each word without external crates
- prints one value per line

`uint256` values are converted from big-endian bytes to decimal with a small base-10 loop. Addresses keep their low 20 bytes and reject non-zero padding. Booleans accept only `0` or `1` in the final byte. `bytes32` is printed as lowercase hex.

## Supported types

| Type | Output |
| --- | --- |
| `uint256` | decimal string |
| `address` | `0x` plus 40 lowercase hex characters |
| `bool` | `true` or `false` |
| `bytes32` | `0x` plus 64 lowercase hex characters |

Anything else returns a custom `DecodeError` and exits with status 2.

## Examples

Decode a boolean:

```console
$ cargo run -- bool 0x0000000000000000000000000000000000000000000000000000000000000001
true
```

Decode a fixed-size byte string:

```console
$ cargo run -- bytes32 0x6162630000000000000000000000000000000000000000000000000000000000
0x6162630000000000000000000000000000000000000000000000000000000000
```

Bad input fails early:

```console
$ cargo run -- uint256 0x00
error: expected 32 bytes of return data, got 1
usage: abidec <types> <hex-data>
```

## Project layout

- `src/main.rs` reads arguments and prints results
- `src/decode.rs` contains the ABI word decoder
- `src/error.rs` defines the error enum
- `tests/decode_test.rs` covers the main decoding paths

## Development

Run the checks with the standard Rust toolchain:

```console
$ cargo test
$ cargo check --all-targets
```

This project uses only `std`; `Cargo.toml` has an empty `[dependencies]` section and there is no build script.

## Limitations

The decoder only handles static types listed above. Dynamic types, tuples, and arrays need an offset-based ABI reader and are out of scope for this exercise. The CLI reads one call at a time and does not connect to a node.

## License

MIT. See `LICENSE`.
