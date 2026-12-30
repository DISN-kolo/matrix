# matrix
42's Matrix exercise.

### Setup (for 42 at least)

Needs Rust 1.85 or newer (edition 2024). On a new machine, install rustup and the toolchain with:

```
./setup.sh
hash -r
cargo build
```

Rust goes to `$CARGO_HOME` and `$RUSTUP_HOME`, or `~/.cargo` and `~/.rustup` if they are unset. `$CARGO_HOME/bin` (by default `~/.cargo/bin`) must be in your `PATH`.

### Run everything

```
for f in examples/*.rs; do name=$(basename "$f" .rs); echo "=== $name ==="; cargo run -q --example "$name" || break; done
```
