# Develop Windkiln

Use a GitHub issue and a short-lived branch such as `codex/2-fixed-step`. Begin with one observable failure. Run the smallest implementation that passes it, then review the design. A bug fix includes its reproduction. Keep generated outputs, local data and secrets out of commits.

Run `python3 -m unittest discover -s tools -v` from the checkout to verify coverage policy. Use rustup, the checked-in toolchain and locked Cargo builds. Keep each desktop executable in an independent workspace with its own lockfile. Use the same release profile and shared paths when comparing implementations.

Include before and after evidence, applicable decision records, recovery instructions and known gaps in each draft pull request. Make it ready after verification. Squash through GitHub when required checks pass. Use semantic versions, version saves and protocols separately, and list migration requirements in the changelog.

## Planned sequence

| Milestone | Product check |
|---|---|
| M0 | Governance, repeatable checks and component coverage |
| M1 · 0.1 | Deterministic headless replay and portable save |
| M2 · 0.2 | Offline desktop garden with raw wgpu |
| M3 · 0.3 | Offline web game and Pages deployment |
| M4 · 0.4 | Six desktop variants and comparisons |
| M5 · 0.5 | Swift and Kotlin device builds |
| M6 · 0.6 | Optional saves, accounts and challenge scores |
| M7 · 0.7–0.8 | Cooperative play, voice and mechanisms |
| M8 · 0.9–1.0 | Device budgets, release qualification and signed distribution |

Release candidates require versioned binaries, checksums, a dependency inventory, benchmark provenance, compatible save versions and documented limitations. Keep store publishing and commercial hosting separate.
