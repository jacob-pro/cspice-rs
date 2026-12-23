# cspice

[![Crates.io](https://img.shields.io/crates/v/cspice.svg)](https://crates.io/crates/cspice)
[![Documentation](https://docs.rs/cspice/badge.svg)](https://docs.rs/cspice)

Safe idiomatic Rust interface for [NASA/JPL’s CSPICE toolkit](https://naif.jpl.nasa.gov/naif/toolkit.html).

## Installation

Install [libclang](https://clang.llvm.org/) and add the following to your Cargo.toml
to download CSPICE during the build.

```toml
[dependencies]
cspice = { version = "0.2", features = ["downloadcspice"] }
```

For supported platforms, local installations and cross-compilation, see the
[`cspice-sys` installation guide](https://github.com/jacob-pro/cspice-rs/blob/master/cspice-sys/README.md#installation).

## Getting started

```rust
use cspice::{coordinates::Rectangular, CSpice};

fn main() {
    let spice = CSpice::acquire();
    let position = Rectangular::from([0.0, -1.0, 1.0]);
    let result = spice.coordinates().rect_to_radec(position);

    println!("Right ascension: {:.2}°", result.ra.to_degrees());
    println!("Declination: {:.2}°", result.dec.to_degrees());
}
```

For an ephemeris query, see the [Moon example](https://github.com/jacob-pro/cspice-rs/blob/master/cspice/examples/moon.rs).
From the repository root, run the example with the included kernels.

```bash
cd cspice/test_data
cargo run -p cspice --example moon --features downloadcspice
```

## Supported operations

- Load and unload kernels.
- Query positions and states by body name or NAIF ID with aberration corrections.
- Convert between ephemeris time, strings, calendar dates and Julian dates.
  Enable the `chrono` feature for conversions with [chrono](https://docs.rs/chrono).
- Convert coordinates and calculate angular separation between vectors.
- Perform interval arithmetic with SPICE cells and windows.
- Search for angular separation events with the geometry finder.

Fallible operations return a Rust `Result` with CSPICE error details.

## Thread safety

CSPICE stores state globally. `CSpice::acquire()` holds a process-wide lock until the
last handle on the current thread is dropped. Keep a handle in scope if you also call
[cspice-sys](https://docs.rs/cspice-sys) directly so those calls share the same lock.
