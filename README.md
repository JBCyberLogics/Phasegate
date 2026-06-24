# PhaseGate

PhaseGate is a phase-gate lock controller for LLM-assisted software projects.
It follows the GSD rule: zero config, auto-detect, and just works. It freezes
completed phases, extracts public contracts, and rejects edits that violate
locked contracts or invent local modules that do not exist.

## Quick Start

```sh
cd cli
cargo run -- init /path/to/project
cd /path/to/project
phasegate status
phasegate verify src/main.rs
phasegate lock --force
```

## Commands

- `phasegate init [project_path]` creates `.phasegate/config.yaml`, contract
  snapshots, default patterns, and an embedded SQLite registry. If `--model`
  is omitted, PhaseGate auto-detects environment credentials, local endpoints,
  and IDE/process hints.
- `phasegate verify [filepath]` checks locked-file permissions, forbidden
  patterns, local module existence, and locked signature drift.
- `phasegate lock --force` freezes current source files, extracts contracts,
  updates SQLite, and advances the phase.
- `phasegate watch` runs a portable polling watcher for save-time verification.
- `phasegate status` prints project, phase, contract, file, hallucination, and
  auto-detect details.
- `phasegate config` reads and updates project settings.

## Repository Layout

- `cli/` Rust binary and verification engine.
- `daemon/` watcher and Python bridge pieces.
- `extension/` VS Code-compatible extension scaffold.
- `installer/` source installers.
- `config/` default templates.
- `docs/` architecture and API notes.
