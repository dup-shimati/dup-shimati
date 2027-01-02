# Changelog

## 0.2.0 - 2027-01-02

- The CLI and TUI list the rules in `physics.me` that a configuration breaks. The change itself still goes through.
- `SetMe` and `ReadState` return the same list in a new `warnings` field.
- The Kotlin processor scores viability as the engine does, so the standard universe reads 0.807 instead of 0.899.
- The engine and the package manifests state version 0.2.0.

## 0.1.1 - 2027-01-02

- The log refuses a record too large to read back and stops writing after a failed write.
- Key generation wipes the seed.
- With no time dimension, viability is 0 in every command, over gRPC and in the Kotlin processor.
- `tablet set` and `tablet compare` accept whole numbers for decimal settings.
- `make test` runs the Emesh compiler tests.
- `LICENSE` holds the complete Business Source License text.

## 0.1.0 - 2027-01-02

First pre-release. Build it from source with `make all` on Linux or macOS.

### What works

- A command line tool and a terminal UI to set the parameters of a universe and compute its destiny.
- An encrypted, signed, hash-chained log of the values you set with `TABLET_PASSPHRASE`.
- `tablet verify` checks the log. [Backup and restore](docs/error-recovery.md#backup-and-restore) covers copying it.
- A gRPC server, `me-engine`, over a Unix socket.

### Known limitations

- The engine checks each value against its type and range. It does not enforce rules that relate two values: it accepts 26 spatial with 22 compact dimensions.
- `tablet claim` and the gate level do not persist between commands.
- `tablet verify` cannot tell that someone removed records from the end of the log. Note the decree count with each backup.
- Snapshots, rollback and export are not built. `tablet hash` prints no hash yet.
- The gRPC server implements `SetMe`, `ReadState` and `HealthCheck`. Every other method answers `Unimplemented`. It needs `--headless` and `[grpc] listen_addr`.
- The me-lam score does not change, because no exploration runs.
- The terminal UI keeps its changes in memory.
- The built programs load the Rust libraries from the build directory, so they do not run after you move them to another machine.
- The Kotlin processor and the Compose viewport are not connected to the engine.
- A power cut that leaves a half-written record padded with zeros stops the log from opening. Restore it from a backup.
- Windows does not work.
- Nobody has independently audited the security. See [SECURITY.md](SECURITY.md).
