# Dup Shimati - Tablet of Destinies
# Top-level build orchestrator
#
# Prerequisites:
#   - Rust toolchain (rustup, cargo) >= 1.88
#   - Go toolchain >= 1.26
#   - JDK >= 21 (LTS), the Gradle wrappers fetch Gradle
#
# Usage:
#   make rust       Build Rust workspace (Nammu + Apsu + Tiamat + ...)
#   make go         Build Go ME engine + TUI (requires Rust libs)
#   make test       Run all tests across all layers
#   make all        Build everything
#   make clean      Clean all build artifacts

.PHONY: proto all rust go test clean rust-test go-test go-test-cgo me-engine tui compose kotlin kotlin-test kotlin-run

# --- Rust Workspace ---

RUST_DIR := rust-workspace
RUST_TARGET := $(RUST_DIR)/target/release

rust:
	cd $(RUST_DIR) && cargo build --release

rust-test:
	cd $(RUST_DIR) && cargo test

rust-bench:
	cd $(RUST_DIR) && cargo bench

rust-clippy:
	cd $(RUST_DIR) && cargo clippy -- -D warnings

rust-doc:
	cd $(RUST_DIR) && cargo doc --no-deps

# --- Go ME Engine ---

ME_ENGINE_DIR := me-engine
me-engine: rust
	cd $(ME_ENGINE_DIR) && go build -o me-engine ./cmd/me-engine/

go-test: rust
	cd $(ME_ENGINE_DIR) && go test ./...
	cd viewport/tui && go test ./...

go-test-cgo: rust
	cd $(ME_ENGINE_DIR) && go test -v ./internal/bridge/ ./internal/server/

# --- gRPC stubs ---

PROTO_BIN := $(CURDIR)/.tools
GO_MODULE := github.com/dup-shimati/dup-shimati/me-engine

# Regenerate the Go stubs after editing service.proto (needs protoc).
proto:
	GOBIN=$(PROTO_BIN) go install google.golang.org/protobuf/cmd/protoc-gen-go@v1.36.12
	GOBIN=$(PROTO_BIN) go install google.golang.org/grpc/cmd/protoc-gen-go-grpc@v1.6.2
	PATH="$(PROTO_BIN):$$PATH" protoc -I proto \
		--go_out=me-engine --go_opt=module=$(GO_MODULE) \
		--go-grpc_out=me-engine --go-grpc_opt=module=$(GO_MODULE) \
		dup_shimati/v1/service.proto

# --- Go TUI ---

TUI_DIR := viewport/tui

cli: rust
	cd $(ME_ENGINE_DIR) && go build -o tablet ./cmd/tablet/

tui: me-engine
	cd $(TUI_DIR) && go build -o tablet ./cmd/tablet/

# --- Combined ---

go: me-engine cli tui

all: rust go kotlin compose

test: rust-test go-test kotlin-test
	@echo "All tests passed."

clean:
	cd $(RUST_DIR) && cargo clean
	cd $(ME_ENGINE_DIR) && go clean
	rm -f $(ME_ENGINE_DIR)/me-engine $(ME_ENGINE_DIR)/tablet
	rm -f $(TUI_DIR)/tablet
	cd destiny && ./gradlew clean --quiet 2>/dev/null || true
	cd viewport/compose && ./gradlew clean --quiet 2>/dev/null || true

# --- Kotlin Destiny Processor ---

kotlin:
	cd destiny && ./gradlew build -x test --quiet

kotlin-test:
	cd destiny && ./gradlew test --quiet

kotlin-run:
	cd destiny && ./gradlew run --quiet

# --- Compose Desktop Viewport ---

compose:
	cd viewport/compose && ./gradlew build --quiet

# --- Advanced Testing ---

test-race: ## Go tests with race detector
	cd $(ME_ENGINE_DIR) && go test -race ./...

bench: ## All benchmarks
	cd $(RUST_DIR) && cargo bench -p nammu
	cd $(RUST_DIR) && cargo bench -p apsu

bench-nammu: ## Crypto benchmarks only
	cd $(RUST_DIR) && cargo bench -p nammu

bench-apsu: ## WAL benchmarks only
	cd $(RUST_DIR) && cargo bench -p apsu

fuzz-parser: ## Fuzz Emesh parser (requires nightly, 60s)
	cd $(RUST_DIR) && cargo +nightly fuzz run fuzz_emesh_parser -- -max_total_time=60

lint: rust-clippy ## Lint all code
	cd $(ME_ENGINE_DIR) && go vet ./...

# --- Development Helpers ---

# Run the ME engine in interactive mode.
run-engine: me-engine
	cd $(ME_ENGINE_DIR) && ./me-engine

# Run the TUI.
run-tui: tui
	cd $(TUI_DIR) && ./tablet

# Verify decree chain integrity (INV-1 through INV-7).
verify:
	@echo "Chain verification requires a running system."
	@echo "Use: ADDU (health check) or LUGALABDUBUR (chain audit)"

# Count lines of code.
loc:
	@echo "=== Lines of Code ==="
	@echo "Rust:"
	@find $(RUST_DIR) -name "*.rs" -exec cat {} + | wc -l
	@echo "Go:"
	@find $(ME_ENGINE_DIR) $(TUI_DIR) -name "*.go" -exec cat {} + | wc -l
	@echo "Emesh:"
	@find emesh -name "*.me" -exec cat {} + | wc -l
	@echo "Spec docs:"
	@find docs -name "*.md" -exec cat {} + | wc -l
