# bindings_generator

Rust FFI bindings generator for `rstsr-ffi`. Uses `bindgen` as a library (with `runtime`
`libclang` loading) together with `syn` and `quote` for AST post-processing and lazy
dynamic-loading wrapper emission.

`bindings_generator` is excluded from the root workspace (`exclude = ["bindings_generator"]`)
so its dependencies, lockfile, and `[profile.dev]` optimization settings stay completely
isolated from the published FFI crates. Building, testing, and linting `bindings_generator`
itself does **not** require `libclang`; `libclang` is only loaded at runtime when executing
the binary.

## Usage

```bash
# Check all host-supported crates against committed output (no files modified)
cargo run --manifest-path bindings_generator/Cargo.toml -- --check

# Check all 7 crates on Linux (including rstsr-accelerate-ffi via Linux stub)
cargo run --manifest-path bindings_generator/Cargo.toml -- --accelerate-linux-stub --check

# Regenerate a single crate in place
cargo run --manifest-path bindings_generator/Cargo.toml -- --crate lapack

# Sync upstream Reference-LAPACK headers before regenerating/checking
RSTSR_LAPACK_REPO=/path/to/lapack \
  cargo run --manifest-path bindings_generator/Cargo.toml -- --crate lapack --check

# Run generator unit tests, clippy, and rustfmt check
cargo test --manifest-path bindings_generator/Cargo.toml
cargo clippy --manifest-path bindings_generator/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path bindings_generator/Cargo.toml -- --check
```
