module github.com/dup-shimati/dup-shimati/me-engine

go 1.26.0

// CGo links against Rust static libraries.
// Build: cd ../rust-workspace && cargo build --release
// Then set CGO_LDFLAGS="-L../rust-workspace/target/release"

require (
	github.com/BurntSushi/toml v1.6.0
	google.golang.org/grpc v1.86.0
	google.golang.org/protobuf v1.36.12
)

require (
	golang.org/x/net v0.60.0 // indirect
	golang.org/x/sys v0.48.0 // indirect
	golang.org/x/text v0.42.0 // indirect
	google.golang.org/genproto/googleapis/rpc v0.0.0-20260921155816-b14227669459 // indirect
)
