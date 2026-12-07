# err_flow

[![GitHub stars](https://img.shields.io/github/stars/JodusMelodus/err_flow)](https://github.com/JodusMelodus/err_flow/stargazers)
[![GitHub license](https://img.shields.io/github/license/JodusMelodus/err_flow)](https://github.com/JodusMelodus/err_flow/blob/main/LICENSE.md)

[![Rust Tests](https://github.com/JodusMelodus/err_flow/actions/workflows/tests.yml/badge.svg)](https://github.com/JodusMelodus/err_flow/actions/workflows/tests.yml)
[![Publish Crate](https://github.com/JodusMelodus/err_flow/actions/workflows/crates.yml/badge.svg)](https://github.com/JodusMelodus/err_flow/actions/workflows/crates.yml)

[![Rust Version](https://img.shields.io/badge/rust-1.70%2B-blue)](https://www.rust-lang.org/)


## Features

- `.debug_panic()` - this will panic only on an error in debug, but still propagates the `Result<T, E>` type when in release mode.
- `.debug_panic_if()` - this will panic if the predicate is met and on an error value in debug, but still propagates the `Result<T, E>` type when in release mode.

## Example usage

Find examples [here](examples/basic.rs)

Run included example with the following command:

```sh
cargo run --example basic
```