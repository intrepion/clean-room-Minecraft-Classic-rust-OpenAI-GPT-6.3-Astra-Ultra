# Windkiln group server

One process hosts one private group and one local SQLite database. All group members can read all worlds on that host. Local play works independently. GitHub Pages hosts the static client. Run this service separately.

## Start a local group

Install Rust with rustup, a C compiler for bundled SQLite and Protocol Buffers' `protoc` on PATH. Run from the repository root. The independent lockfile covers Axum, ConnectRPC, Buffa code generation, Tokio and rusqlite. The build script compiles the [v1 API](../proto/windkiln/v1/garden.proto) into Cargo's output directory.

```sh
cargo build --manifest-path server/Cargo.toml --locked
export WINDKILN_DB="$PWD/windkiln.db"
export WINDKILN_ORIGIN=http://127.0.0.1:4331
server/target/debug/windkiln-server invite-owner
server/target/debug/windkiln-server serve
```

Copy the invitation from the terminal privately. In the web game, open Pause → World sync. Use `http://127.0.0.1:8787` and paste the invitation. Choose a world ID with 1–80 letters, digits, hyphens or underscores. **Upload world** shares the current save with the group. **Open a copy** creates a new local save. Browser tokens live in memory. Reloading requires a new invitation. Pair another device before disconnecting to keep access to the identity.

- The default bind address is `127.0.0.1:8787`. Override with `WINDKILN_BIND`. The server speaks cleartext HTTP/1.1 and HTTP/2. Keep it on loopback behind a TLS proxy for remote use. Forward HTTP/1.1 WebSocket upgrades and support HTTP/2 for native duplex calls.
- Set `WINDKILN_ORIGIN` to one exact web origin, including scheme and port if nonstandard. Omit paths and trailing slashes. Without it, use the same origin. Avoid sharing that origin with unrelated apps.
- Treat invitations and bearer tokens as secrets. Invitations are single-use for 24 hours. Sessions expire after 30 days. The server stores SHA-256 digests of 256-bit random secrets. Revoking a device also invalidates its unclaimed invitations. The host can issue a fresh owner invitation from its terminal.
- Visitors may read and move. Builders may also save and edit. Moderators may invite and revoke visitors and builders. Owners may also invite moderators and revoke any device. Each user can pair or revoke their own devices.
- Monitor disk space. Versions retain full snapshots, including historical edits, without automatic pruning. Back up the live database using SQLite's backup API, or stop the process before copying the database and any WAL files together. Restore to a separate path and load a known revision before switching hosts.

## Protocol and consistency

Use the generated Garden client or send Connect JSON POST requests under `/windkiln.v1.Garden/`. Send the session as `Authorization: Bearer <token>` after Claim. In JSON, encode 64-bit integers as decimal strings and bytes as base64. Readiness can be checked with GET `/health`.

Save accepts the last seen revision, or zero for a fresh world. Concurrent uploads from the same base preserve both versions. The losing upload returns a new fork ID. Keep that ID for future loads. Load accepts an exact revision or zero for the head. To restore a historical version, load it and save a copy under a new ID.

Play admits up to 16 concurrent streams. The first command sends a world ID and a last known revision. A join response supplies a full snapshot when revisions differ. The server simulates quantized inputs at up to 60 ticks per second and publishes ordered edits after SQLite commit. It keeps movement in memory. To undo, send the revision of your own edit. Later changes to that cell or a replacement save invalidate the undo. After a stale session or a slow receiver, reopen Play and send the last confirmed revision.

Submit verifies the optional `mill-v1` challenge on a fresh seed 42 world with the shared engine. The server accepts up to 3,600 ticks with a single final copper placement and derives the score from replay length. It stores personal bests and returns the group best. See the schema for input encoding.

## Verification

```sh
cargo fmt --manifest-path server/Cargo.toml --check
cargo clippy --manifest-path server/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path server/Cargo.toml --locked
cargo +1.100.1 llvm-cov --manifest-path server/Cargo.toml --locked --json --summary-only --output-path target/server-lines.json
cargo +nightly-2026-12-16 llvm-cov --manifest-path server/Cargo.toml --locked --branch --json --summary-only --output-path target/server-branches.json
```

Use matching Rust LLVM tools and cargo-llvm-cov. Compare the lines and branches of server/src only. Generated code and client fixtures live outside that directory. Network tests use loopback sockets and isolated databases. For browser verification, build the server and web client, export `WINDKILN_SERVER_BIN="$PWD/server/target/debug/windkiln-server"` from the root and run `npm run test:e2e -- tests/sync.spec.ts` in clients/web. The test creates a temporary host, claims a fresh device, uploads a world and opens a copy.
