"""Prompt-card builder used by the daemon every ten turns."""

from __future__ import annotations


def build_context_card(phase: int, locked_contracts: int) -> str:
    return (
        f"PhaseGate active. Current phase: {phase}. "
        f"Locked contracts: {locked_contracts}. "
        "Use only existing symbols unless the current phase explicitly creates them."
    )
