# cspice-sys

[![crates.io](https://img.shields.io/crates/v/cspice-sys.svg)](https://crates.io/crates/cspice-sys)
[![docs.rs](https://docs.rs/cspice-sys/badge.svg)](https://docs.rs/cspice-sys/latest/cspice_sys/)

Unsafe bindings to the NAIF [SPICE Toolkit](https://naif.jpl.nasa.gov/naif/index.html).

Read the [official CSPICE documentation online](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/index.html)

*Please note this is a complete replacement of the 0.x version of the crate, under a new maintainer*

## Installation

[bindgen](https://github.com/rust-lang/rust-bindgen) requires [libclang](https://clang.llvm.org/)
to generate bindings at build time. Supply the native CSPICE library using either method below.

### Automatic download

Enable `downloadcspice` to fetch a prebuilt toolkit from NAIF on 64-bit Linux, macOS or
Windows. Clean builds require internet access.

```toml
[dependencies]
cspice-sys = { version = "1", features = ["downloadcspice"] }
```

### Local installation

Extract the [CSPICE toolkit](https://naif.jpl.nasa.gov/naif/toolkit_C.html) and set
the `CSPICE_DIR` environment variable to point to this directory.

**WARNING**: On Unix like systems you will likely need to rename `lib/cspice.a` to `lib/libcspice.a` so that it can be
successfully linked.

See the [GitHub workflow](https://github.com/jacob-pro/cspice-rs/blob/master/.github/workflows/rust.yml)
for setup examples.

## Cross-compilation

Set `CSPICE_DIR` to a toolkit built for the target platform. To override Clang’s
arguments during binding generation, set `CSPICE_CLANG_TARGET` for `--target` and
`CSPICE_CLANG_ROOT` for `--sysroot`.
