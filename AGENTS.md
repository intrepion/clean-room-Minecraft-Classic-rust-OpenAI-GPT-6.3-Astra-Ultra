# Working in Windkiln

Read the affected decisions under docs/decisions. Use an issue-linked feature branch and a draft PR. Use the public seams in docs/testing and work one failing test at a time. Run format checks, affected component tests and integration checks before requesting review.

Keep simulation free of rendering, storage, clocks and networking. Graphics must use raw wgpu for the game. Each desktop UI owns its lockfile. Protect deterministic ordering. Never pass wall time, frame rate or job completion order into a simulation decision.

Record new dependencies, changes to portability, measured trade-offs, coverage exceptions and original asset provenance. Never import reference-game assets or source. Report unmeasured values explicitly. Do not run untrusted PR code on a personal runner.
