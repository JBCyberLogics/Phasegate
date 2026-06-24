"""Editor-facing feedback adapter."""

from __future__ import annotations

import json
import sys


def emit_feedback(payload: dict) -> None:
    print(json.dumps({"event": "verification_result", "payload": payload}))


if __name__ == "__main__":
    emit_feedback({"message": sys.stdin.read().strip()})
