# Shared desktop play

The six desktop clients use the same optional ConnectRPC client. Default builds exclude the online transport. Building it requires Protocol Buffers' `protoc`, a C toolchain and CMake.

Start a [group host](../../../server/README.md) and use the web client to upload a world. Issue a single-use invitation for each desktop device. Run from the repository root in Bash and supply the invitation at the hidden prompt.

```sh
client=raw-wgpu
cargo build --locked --manifest-path "clients/desktop/$client/Cargo.toml" --features online
read -rsp 'Invitation> ' ticket
echo
WINDKILN_INVITATION="$ticket" "clients/desktop/$client/target/debug/windkiln-$client" \
  --server http://127.0.0.1:8787 --world mill
unset ticket
```

Replace `raw-wgpu` with `egui`, `gpui`, `iced`, `slint` or `no-ui` as needed. Remote hosts require an HTTPS origin with HTTP/2 streaming. Cleartext HTTP is available for loopback testing. A session lives in memory until exit. Use a fresh invitation to rejoin.

- Both flags are required to connect. Offline replay arguments cannot be mixed with them.
- Movement is predicted locally from the same quantized input as the host. Other players appear as couriers with a scarf and goggles.
- Visitors can explore. Builders, moderators and owners can edit. Shared changes appear after the host commits them. Z and Y undo and redo your own eligible edits.
- Opening a menu stops your input. Other players keep moving. Local save and load actions are unavailable while connected. Losing the connection ends the session.

Run the integration tests with `cargo test --locked --manifest-path clients/desktop/online/Cargo.toml`. They start a local, in-memory host on a random loopback port and create temporary identities.
