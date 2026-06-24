# API

## CLI

```text
phasegate init [project_path] [--force] [--model <model>]
phasegate verify [filepath] [--phase <phase>] [--json] [--strict]
phasegate lock [--force] [--phase <phase>] [--dry-run]
phasegate watch [--daemonize] [--port <port>] [--no-context]
phasegate status [--json]
phasegate config set|get|list|unset
```

`init` is zero-config by default. When `--model` is omitted, PhaseGate scans:

- IDE/process names: `code`, `antigravity`, `cursor`, `opencode`, `ollama`
- ports: `9876`, `11434`, `4891`, `8080`
- env vars: `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GOOGLE_API_KEY`,
  `CODEX_API_KEY`

`status --json` includes an `auto_detect` object:

```json
{
  "auto_detect": {
    "enabled": true,
    "selected_agent": "vscode",
    "selected_model": "gpt-4o",
    "detected_provider": "openai",
    "detected_endpoint": null,
    "credentials": ["OPENAI_API_KEY"],
    "processes": ["code"],
    "open_ports": [9876],
    "active_model_hint": null
  }
}
```

`verify --json` emits:

```json
{
  "passed": false,
  "file": "src/main.rs",
  "phase": 2,
  "issues": [
    {
      "line": 1,
      "severity": "error",
      "error_type": "symbol_existence",
      "message": "Referenced local module `future` does not exist",
      "suggestion": "Create the module in this phase or remove the forward reference."
    }
  ]
}
```

## Editor Protocol

The extension currently integrates by invoking the CLI. The daemon modules
define the JSON event vocabulary for a WebSocket transport:

- `file_saved`
- `verification_result`
- `context_injection`
- `phase_changed`
- `contract_updated`
