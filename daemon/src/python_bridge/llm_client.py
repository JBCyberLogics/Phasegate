"""Minimal provider bridge for PhaseGate context feedback."""

from __future__ import annotations

import os
from dataclasses import dataclass


@dataclass
class ProviderConfig:
    provider: str
    model: str
    api_key_env: str


PROVIDERS = {
    "openai": ProviderConfig("openai", "gpt-4o", "OPENAI_API_KEY"),
    "anthropic": ProviderConfig("anthropic", "claude-3.5-sonnet", "ANTHROPIC_API_KEY"),
    "google": ProviderConfig("google", "gemini-pro", "GOOGLE_API_KEY"),
}


def has_credentials(provider: str) -> bool:
    config = PROVIDERS[provider]
    return bool(os.getenv(config.api_key_env))


def build_feedback(message: str, suggestion: str | None = None) -> str:
    suffix = f"\nSuggested repair: {suggestion}" if suggestion else ""
    return f"PhaseGate rejected the last edit: {message}{suffix}"
