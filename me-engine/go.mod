module github.com/dup-shimati/dup-shimati/me-engine

go 1.24

// CGo links against Rust static libraries.
// Build: cd ../rust-workspace && cargo build --release
// Then set CGO_LDFLAGS="-L../rust-workspace/target/release"

require github.com/BurntSushi/toml v1.5.0
