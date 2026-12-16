# Windkiln

*Build the world. Shape the wind.*

An original first-person creative sandbox about connecting wind-powered machines in a garden of floating islands. Build with clay, stone, wood and copper, then follow the current from a turbine to a dark lantern.

[**Play Windkiln**](https://intrepion.github.io/clean-room-Minecraft-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/) · [Measurements](docs/benchmarks/README.md) · [Architecture](docs/decisions/README.md) · [Development](CONTRIBUTING.md) · [Verification](docs/testing/README.md) · [Roadmap](https://github.com/intrepion/clean-room-Minecraft-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/milestones)

![Windkiln title menu and floating windmill gardens](docs/sky-garden.png)

## Restore the lights

Walk across the bridge, follow the copper blocks from the windmill and place copper in the gap. When all three lamps glow, explore the outer islands or make a new circuit. The first garden is 64 blocks across, with 16 building materials and a nine-slot hotbar.

| Action | Controls |
|---|---|
| Walk, jump and fly | WASD, Space, F |
| Look, remove, place, sample | Mouse, left, right, middle click |
| Choose a block | 1–9, wheel, B on web or E on desktop |
| Undo, redo, respawn, pause | Z, Y, R, Escape |
| Save or load | Web pause menu or desktop F5 and F9 |

## Run locally

Install rustup, then run `cargo run --release --locked --manifest-path clients/desktop/raw-wgpu/Cargo.toml`. A local world needs no server. See the [browser instructions](CONTRIBUTING.md#play-in-a-browser) and [optional group server](server/README.md).

## More ways to play

- In the browser, pause and choose **Blueprints**. Aim at two opposite corners or type their coordinates. Copy, rotate and paste a selection of up to 4,096 cells. Pasting copies air as well. Keep a backup before large edits. You can undo eight batches in the open garden.
- Choose **Mill challenge** for a timed run. You have one copper placement to light all three lamps in 60 seconds. The original garden returns afterward. If you connect to a group, use **Submit replay** to share the run. The server verifies it before posting a time.
- To build with friends, use the [group server guide](server/README.md). Browser players can upload, restore and share gardens. Desktop players can [join over HTTP/2](clients/desktop/online/README.md). Optional encrypted voice is available in the browser during shared play.

| Platform | What you can run |
|---|---|
| [Web](clients/web) | Offline play after first load, export, touch input, blueprints, challenge, group services and voice |
| [Windows, macOS and Linux](CONTRIBUTING.md#client-matrix) | Offline local play with six interfaces, plus optional shared play |
| [iOS](clients/ios) and [Android](clients/android) | Native controls, offline garden and local save |
| [Server](server) | Invited groups, versioned saves, challenges, multiplayer and optional voice grants |

## Project status

Run `cargo run --release --locked -p windkiln-engine --bin windkiln-replay` to play back the first windmill solution headlessly.

In development. The [decision records](docs/decisions/README.md) describe the agreed design. Open issues track work still to be delivered. Performance targets are provisional until measured with the same workloads on identified machines.

## License

Original source and documentation use the [MIT license](LICENSE). Original creative assets use [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). See the [provenance register](assets/README.md).
