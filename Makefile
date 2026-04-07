# Dup Shimati - Tablet of Destinies
# Top-level build orchestrator
#
# Prerequisites:
#   - Rust toolchain (rustup, cargo) >= 1.80
#   - Go toolchain >= 1.24
#   - Kotlin/JVM >= 21 (LTS), Gradle >= 9.4
#
# Usage:
#   make rust       Build Rust workspace (Nammu + Apsu + Tiamat + ...)
#   make go         Build Go ME engine + TUI (requires Rust libs)
#   make test       Run all tests across all layers
#   make all        Build everything
#   make clean      Clean all build artifacts

.PHONY: all rust go test clean rust-test go-test go-test-cgo me-engine tui compose kotlin kotlin-test kotlin-run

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
CGO_LDFLAGS := -L../$(RUST_TARGET)
CGO_CFLAGS :=

me-engine: rust
	cd $(ME_ENGINE_DIR) && \
		CGO_LDFLAGS="$(CGO_LDFLAGS)" \
		go build -o me-engine ./cmd/me-engine/

go-test: rust
	cd $(ME_ENGINE_DIR) && \
		CGO_LDFLAGS="$(CGO_LDFLAGS)" \
		go test ./...

go-test-cgo: rust
	cd $(ME_ENGINE_DIR) && \
		CGO_LDFLAGS="$(CGO_LDFLAGS)" \
		go test -v ./internal/bridge/ ./internal/server/

# --- Go TUI ---

TUI_DIR := viewport/tui

tui: me-engine
	cd $(TUI_DIR) && go build -o tablet ./cmd/tablet/

# --- Combined ---

go: me-engine tui

all: rust go kotlin compose

test: rust-test go-test kotlin-test
	@echo "All tests passed."

clean:
	cd $(RUST_DIR) && cargo clean
	cd $(ME_ENGINE_DIR) && go clean
	rm -f $(ME_ENGINE_DIR)/me-engine
	rm -f $(TUI_DIR)/tablet
	cd destiny && ./gradlew clean --quiet 2>/dev/null || true
	cd viewport/compose && gradle clean --quiet 2>/dev/null || true

# --- Kotlin Destiny Processor ---

kotlin:
	cd destiny && ./gradlew build -x test --quiet

kotlin-test:
	cd destiny && ./gradlew test --quiet

kotlin-run:
	cd destiny && ./gradlew run --quiet

# --- Compose Desktop Viewport ---

compose:
	cd viewport/compose && gradle build --quiet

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
