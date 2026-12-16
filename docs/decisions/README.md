# Windkiln architecture decisions

Accepted design, 16 December 2026. These decisions describe direction. The [milestones](https://github.com/intrepion/clean-room-Minecraft-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/milestones) and tests identify delivered capabilities. No performance advantage is assumed. Each decision lists the alternative or cost and the evidence needed to revisit it.

## 0001 · Independent creative sandbox

Build a first-person garden among floating islands. Players have unlimited resources, flight, walking, swimming, an inventory, undo and creative editing tools. Wind machines and musical challenges are optional. Survival requirements would change the creative loop. Revisit with player feedback. Original branding is Windkiln, with the line “Build the world. Shape the wind.” The name received a preliminary search only. See #11.

## 0002 · Shared Rust

Use purpose-specific Rust modules behind a shared game API. Keep terrain, commands, simulation and portable saves independent of the platform. Swift and Kotlin own lifecycle, native services, input and view surfaces. Astro hosts the WebAssembly client. Extra boundary code trades against repeated behavior in each language. Compare native and browser replays and device tests in #2 and #6.

## 0003 · Fixed steps

Begin at 60 ticks per second with integer state, quantized inputs, seeded randomness and ordered events. Hash authoritative state per version and replay. Time interpolation is cosmetic. Measure 20, 30 and 60 Hz on identical elapsed workloads. Lower rates increase response latency. #2 covers discrete directional wind events with bounded propagation. Keep active devices independent of render distance. #11 adds musical sequences and moving mechanisms.

## 0004 · Ownership

One simulation writer owns each world. Use contiguous data, stable IDs and ordered commands. Isolate CPU-heavy work, disk and asynchronous networking from simulation decisions. Commit jobs in deterministic order. Introduce an ECS or parallel writes only if profiling justifies their complexity. Measure tick tails under load in #8.

## 0005 · World storage

Start with finite seeded worlds, 16³ chunks and a dense reference. Compare palette compression, run-length and sparse storage under identical edits in #10. Measure memory, throughput and random access before selecting a default. Planned dimensions are 64³, 128×128×96, 256×256×128 and 512×512×256 in width, depth and height. Validate memory bounds before custom allocation.

## 0006 · Meshing

Use hidden-face removal as a portable baseline. Compare naive, greedy, binary greedy and GPU approaches using surface equivalence tests, rebuild latency, memory and draw costs. Preserve chunk seams, transparency and lighting. GPU compute excludes some compatibility devices. See #10.

## 0007 · Renderer

Use raw wgpu for the game. Share geometry, shaders and material definitions. Prefer DX12, Metal, Vulkan or WebGPU with compatible GL paths where validated. A compatibility tier avoids mandatory compute and storage buffers. Standard, enhanced and experimental tiers trade visual effects for measured cost. Keep single-threaded browser startup viable on a static origin. Verify fallback hardware and surface recreation in #3, #4 and #6.

## 0008 · UI variants

Separate raw wgpu (default), no UI, GPUI, egui, Slint and Iced with independent workspaces and lockfiles. Share application commands, menu model and replay inputs. Measure controlled overhead and complete application overhead separately. If a toolkit controls its window or graphics backend, report the integration cost and document any required deviation. See #5.

## 0009 · Portability and offline ownership

Local play requires no account. Use versioned checksummed saves, a filesystem on native platforms and IndexedDB in the browser. Cache the game after first load, support file export and flag quota errors. Preserve divergent revisions as independent saves. Explicitly opt a world into sync or create a server-owned world. Favor keeping both copies over silent merges. Test corruption, quota and interruption in #4 and #7.

## 0010 · Cooperative authority

Target 16 invited players, local prediction and authoritative ordered validation. Reconnect from the last confirmed revision. Reject undo when a later player replaced an edit. Establish server-local identities, revocable device sessions and visitor, builder, moderator and owner permissions. Verify optional scores by replay on versioned challenges. The extra state buys conflict recovery. Test reconnect and latency in #8.

## 0011 · Transport

Use Protocol Buffers and ConnectRPC on Axum. Separate request/response management, snapshots and a bidirectional play stream. Use Connect over HTTP/2 on native and the Connect-Web WebSocket bridge for browser duplex. Isolate evolving APIs. Reconsider transport only after congestion and latency measurements. See #7 and #8.

## 0012 · SQLite

Use local WAL storage, transactional revision updates, a serialized writer, snapshots and restore tests. Keep movement in memory. A single writer limits sustainable throughput, so measure queue depth and acknowledgement latency in #7. Migrate backed-up saves explicitly.

## 0013 · Voice and privacy

Keep WebRTC optional, with Opus, a self-hostable forwarding unit, TURN, push-to-talk, group and proximity channels, individual controls and speaking indicators. A relay adds operating cost but reduces speaker uploads. Require verified end-to-end keys for private mode. Refuse a downgrade. Disable voice, recording, public discovery, telemetry, sync and crash uploads by default. Verify failure without loss of gameplay in #8.

## 0014 · Measurement

Use a Rust orchestrator, identical versioned replay and uninstrumented production releases. Retain raw observations, locked dependency graphs, sizes and hardware metadata. Report CPU time, memory, presentation intervals and unavailable signals honestly. Controlled comparisons use balanced randomized order, 15 s warm-up, 60 s measurement and at least ten repetitions. Compare medians, MAD, tail percentiles and 95% bootstrap intervals against calibrated noise. Hosted smoke runs identify concerns only. See #12.

## 0015 · Verification

Start with failing behavioral tests. Gate per-component line and branch ratios, aim for 100%, document instrumentation gaps and keep nightly coverage separate from stable products. Use properties, differential tests, mutation, fuzzing, deterministic scenes, end-to-end play, compatibility, faults and soak tests. Prioritize changed code on PRs and run broader suites on schedules. See [verification](../testing/README.md) and #9.

## 0016 · Dependencies

Prefer stable or LTS tools, lock exact resolutions, audit each independent graph, group routine updates and isolate breaking upgrades. Keep unsafe code confined to justified boundaries with safety invariants. Review build time, size, maintenance, provenance and duplicate dependencies before adding frameworks. See #5 and #9.

## 0017 · Delivery

Use issues, feature branches, draft PRs, required checks and squash merges. Deploy the static Astro site under the repository prefix from verified main only. Keep the server independently deployable. Publish benchmark methodology with results and checksummed releases with compatibility notes. Deploying a new web client must preserve saves. See #1 and #4.

## 0018 · Provenance

MIT for code and documentation, CC BY 4.0 for original creative assets. Preserve external notices. Keep [asset provenance](../../assets/README.md), dependencies and release inventories reviewable. Document substitutions and recheck licensing before redistributing binaries. See #9.
