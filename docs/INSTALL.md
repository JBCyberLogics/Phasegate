# Install

## From Source

```sh
cd phasegate/cli
cargo install --path .
```

## Project Setup

```sh
phasegate init .
phasegate status
```

The initializer creates `.phasegate/config.yaml`, `.phasegate/contracts.json`,
`.phasegate/embeddings.json`, `.phasegate/patterns.json`, and
`.phasegate/phasegate.db`.

`config/default_phasegate.json` preserves the external JSON contract. Project
runtime config is written as YAML at `.phasegate/config.yaml`; the JSON
`phases` auto-inference settings are named `phase_detection` there because
`phases` is already the lockable phase map.
