# cspice-rs

[![Build](https://github.com/jacob-pro/cspice-rs/actions/workflows/rust.yml/badge.svg)](https://github.com/jacob-pro/cspice-rs/actions/workflows/rust.yml)
[![Crates.io](https://img.shields.io/crates/v/cspice.svg)](https://crates.io/crates/cspice)
[![Documentation](https://docs.rs/cspice/badge.svg)](https://docs.rs/cspice)
[![License](https://img.shields.io/crates/l/cspice.svg)](./LICENSE)

Rust bindings for [CSPICE](https://naif.jpl.nasa.gov/naif/toolkit.html), the spacecraft geometry
toolkit from NASA/JPL's
[Navigation and Ancillary Information Facility](https://naif.jpl.nasa.gov/).

| Crate | Description |
| --- | --- |
| [`cspice`](./cspice) | Safe, thread-serialised wrappers around the most commonly used subsystems. |
| [`cspice-sys`](./cspice-sys) | Raw unsafe FFI bindings to the full CSPICE API, generated with [bindgen](https://github.com/rust-lang/rust-bindgen). |

## Contributing

Issues and pull requests are welcome.

CI runs the test suite on Linux, macOS and Windows, as well as formatting and linting.
Use the Makefile to run the same formatting and tests locally:

```bash
make format
make test
```

## License

This repository is licensed under the GNU LGPL-3.0. CSPICE itself is distributed by NAIF under
its [own terms](https://naif.jpl.nasa.gov/naif/toolkit.html) and is only downloaded or linked at
build time.
