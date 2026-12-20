# cspice-rs

[![Build](https://github.com/jacob-pro/cspice-rs/actions/workflows/rust.yml/badge.svg)](https://github.com/jacob-pro/cspice-rs/actions/workflows/rust.yml)
[![Crates.io](https://img.shields.io/crates/v/cspice.svg)](https://crates.io/crates/cspice)
[![Documentation](https://docs.rs/cspice/badge.svg)](https://docs.rs/cspice)
[![License](https://img.shields.io/crates/l/cspice.svg)](./LICENSE)

Rust bindings for [CSPICE](https://naif.jpl.nasa.gov/naif/toolkit.html), the spacecraft geometry
toolkit from NASA/JPL's
[Navigation and Ancillary Information Facility](https://naif.jpl.nasa.gov/). SPICE provides
ephemerides, reference frame transformations, time system conversions and orientation data for
planetary science and mission design.

| Crate | Description |
| --- | --- |
| [`cspice-sys`](./cspice-sys) | Raw unsafe FFI bindings to the full CSPICE API, generated with [bindgen](https://github.com/rust-lang/rust-bindgen). |
| [`cspice`](./cspice) | Safe, thread-serialised wrappers around the most commonly used subsystems. |

The safe API is still growing. For anything not yet wrapped, `cspice-sys` exposes the complete
CSPICE C API as `unsafe` functions.

## Building

`cspice-sys` links against the CSPICE C library, which is **not bundled** with this repository.
There are three ways to provide it:

1. **Download during build** (easiest): enable the `downloadcspice` feature of `cspice`, which
   fetches a prebuilt package from
   [naif.jpl.nasa.gov](https://naif.jpl.nasa.gov/pub/naif/toolkit/C/) into the build directory.
   Supported for 64-bit Linux, macOS and Windows.
2. **Environment variable**: set `CSPICE_DIR` to the path of an unpacked
   [CSPICE toolkit](https://naif.jpl.nasa.gov/naif/toolkit.html) containing `include/SpiceUsr.h`
   and `lib/libcspice.a`.
3. **System installation**: if `/usr/lib/libcspice.a` exists on Linux or macOS it is used
   automatically.

Bindings are generated at build time, so [libclang](https://clang.llvm.org/) must be available.
For cross-compilation the bindgen target and sysroot can be overridden with the `CSPICE_CLANG_TARGET`
and `CSPICE_CLANG_ROOT` environment variables.

```toml
[dependencies]
cspice = { version = "0.2", features = ["downloadcspice"] }
```

## Usage

See [`cspice/examples/moon.rs`](./cspice/examples/moon.rs) for a runnable example: it loads the
leap second kernel and a planetary ephemeris, converts a UTC string into ephemeris time and
queries the state of the Moon relative to the Earth.

```bash
cd cspice/test_data
cargo run -p cspice --example moon --features downloadcspice
```

## Coverage

The `cspice` crate currently wraps:

- **Kernel management**: `furnsh` / `unload`
- **Ephemeris (SPK)**: position and state queries by body name or NAIF ID, with aberration
  corrections
- **Time**: `Et` seconds-past-J2000, string conversion in both directions, calendars, Julian
  dates and optional `chrono` conversions.
- **Coordinates**: rectangular, azimuth/elevation and related systems
- **Vectors**: angular separation between 3D vectors
- **Error handling**: integration with Rust's `Result<>` type
- **Cells and windows**: SPICE `SpiceCell` based interval arithmetic
- **Geometry finder**: angular separation searches

## Contributing

Issues and pull requests are welcome.

CI runs the test suite on Linux, macOS and Windows, as well as formatting and linting.
Use the Makefile to run formatting and tests locally:

```bash
make format
make test
```

## License

This repository is licensed under the GNU LGPL-3.0. CSPICE itself is distributed by NAIF under
its [own terms](https://naif.jpl.nasa.gov/naif/toolkit.html) and is only downloaded or linked at
build time.
