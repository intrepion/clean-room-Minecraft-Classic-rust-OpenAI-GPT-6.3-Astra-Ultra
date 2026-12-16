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

## Play together

1. Upload a world and choose **Join live**. The browser creates a local copy of the latest server snapshot. New edits in this copy are shared until you leave. The original local save stays separate.
2. In **World sync**, open **Pair another device or invite someone**. Choose **Builder** for a collaborator or **Visitor** for a spectator. Send the one-time code, server address and world ID privately. The new player enters these and chooses **Join live**.
3. The HUD shows the player count and last committed revision. Other players appear as couriers. Use Z and Y to undo and redo your own confirmed edits. **Leave live** keeps your local copy. **Disconnect this device** revokes its credential.

If the connection breaks or the host replaces a world, rejoin from World sync. In the same tab, the browser offers the last confirmed revision and receives a fresh snapshot if the host is ahead. Rejoining always keeps the disconnected copy separate. Changes made offline stay local unless explicitly uploaded. Edits awaiting a server response may already be committed. Check the new copy before repeating them.

### Optional self-hosted voice

Voice is off by default. To enable it, operate a [self-hosted LiveKit server](https://docs.livekit.io/home/self-hosting/) dedicated to this private group. Configure the Windkiln server process with all three environment variables below. Keep credentials in the server's secret store, out of the browser, source tree, logs and shell history.

| Variable | Value |
| --- | --- |
| `WINDKILN_LIVEKIT_URL` | Browser-reachable `wss://` endpoint. A local test can use loopback `ws://`. |
| `WINDKILN_LIVEKIT_KEY` | The self-hosted server's API key ID |
| `WINDKILN_LIVEKIT_SECRET` | The corresponding high-entropy API secret of at least 32 bytes |

The Voice RPC issues a signed [LiveKit grant](https://docs.livekit.io/frontends/reference/tokens-grants/) only for the device's active game room. It allows subscribing and publishing microphone audio. The device ID is the participant ID. Use one dedicated deployment per group because the room name is derived from the world ID. The two-minute expiry bounds initial admission. Revocation blocks new grants. A modified client with an existing media connection may remain connected until the LiveKit administrator removes that participant. Browser microphone access requires an explicit user action and a secure context.

### Using private voice

In the browser, join live play, pause and choose **Private voice**. One member generates a fresh key and shares it outside the game over an authenticated private channel. Compare the entire key and confirm group membership before joining. Use a new key after membership changes. The group key goes to a browser encryption worker. Windkiln does not store it with a world, invitation or server session.

Joining requests microphone permission. Hold V during play or hold the on-screen button to transmit. Pausing, releasing the key or losing focus closes the audio gate. **Leave voice** stops the microphone. Per-player sliders and a mute-all control affect reception. Nearby listening fades to silence at 24 blocks. Distance is a listening preference. All room members with the key can listen to group audio.

A relay sees connection metadata and speaking activity. People who receive your key can reproduce or record what they hear. Key comparison is manual. The client requires support for encrypted media and stops on encryption errors or relay reconnection. If joining fails, verify your relay and browser settings and try again. The game remains usable without voice.

## Protocol and consistency

Use the generated Garden client or send Connect JSON POST requests under `/windkiln.v1.Garden/`. Send the session as `Authorization: Bearer <token>` after Claim. In JSON, encode 64-bit integers as decimal strings and bytes as base64. Readiness can be checked with GET `/health`.

Save accepts the last seen revision, or zero for a fresh world. Concurrent uploads from the same base preserve both versions. The losing upload returns a new fork ID. Keep that ID for future loads. Load accepts an exact revision or zero for the head. To restore a historical version, load it and save a copy under a new ID.

In browsers, open a WebSocket to the Play route using the `connectrpc.1+json` subprotocol. Send an `M` frame containing the JSON header pairs, then one `B` frame per JSON command. Credentials belong in the authorization metadata. Keep them out of URLs. Native clients can use generated bidirectional ConnectRPC streams over HTTP/2.

Play admits up to 16 concurrent streams. The first command sends a world ID and a last known revision. A join response supplies a full snapshot when revisions differ. The server simulates quantized inputs at up to 60 ticks per second and publishes ordered edits after SQLite commit. It keeps movement in memory. To undo, send the revision of your own edit. Later changes to that cell or a replacement save invalidate the undo. After a stale session or a slow receiver, reopen Play and send the last confirmed revision.

Submit verifies the optional `mill-v1` challenge on a fresh seed 42 world with the shared engine. The server accepts up to 3,600 ticks with a single final copper placement and derives the score from replay length. It stores personal bests and returns the group best. Leaderboard returns the requesting user’s best time and the ten fastest anonymous personal bests in 60 Hz ticks. See the schema for input encoding.

## Verification

```sh
cargo fmt --manifest-path server/Cargo.toml --check
cargo clippy --manifest-path server/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path server/Cargo.toml --locked
cargo +1.100.1 llvm-cov --manifest-path server/Cargo.toml --locked --json --summary-only --output-path target/server-lines.json
cargo +nightly-2026-12-16 llvm-cov --manifest-path server/Cargo.toml --locked --branch --json --summary-only --output-path target/server-branches.json
```

Use matching Rust LLVM tools and cargo-llvm-cov. Compare the lines and branches of server/src only. Generated code and client fixtures live outside that directory. Network tests use loopback sockets and isolated databases. For browser verification, build the server and web client, export `WINDKILN_SERVER_BIN="$PWD/server/target/debug/windkiln-server"` from the root and run `npm run test:e2e -- tests/sync.spec.ts` in clients/web. The tests create temporary hosts, claim devices, upload and restore a world, and check shared edits in two isolated browsers.
