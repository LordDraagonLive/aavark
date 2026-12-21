"""Read-only local VoiceStudio readiness probe.

This never starts VoiceStudio, reads voice profiles, opens audio devices, or
sends text for synthesis. It only checks the installed executable/config and a
loopback health endpoint when the owner has already started the service.
"""

from __future__ import annotations

import argparse
import json
import os
import urllib.error
import urllib.request
from pathlib import Path


def find_install() -> Path | None:
    candidates = [
        Path(os.environ.get("LOCALAPPDATA", "")) / "VoiceStudio",
        Path(os.environ.get("PROGRAMFILES", "")) / "VoiceStudio",
    ]
    for path in candidates:
        if (path / "VoiceStudio.exe").is_file() and (path / "resources" / "config" / "app.json").is_file():
            return path
    return None


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--health", action="store_true", help="also query the existing loopback service")
    args = parser.parse_args()
    install = find_install()
    result: dict[str, object] = {
        "installed": install is not None,
        "startedByProbe": False,
        "profileAccessed": False,
        "audioAccessed": False,
    }
    if install is None:
        print(json.dumps(result, sort_keys=True))
        return 1
    config = json.loads((install / "resources" / "config" / "app.json").read_text(encoding="utf-8"))
    port = int(config["ports"]["backend"])
    result["install"] = str(install)
    result["port"] = port
    result["health"] = "not_checked"
    if args.health:
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/health", timeout=2) as response:
                result["health"] = "ok" if 200 <= response.status < 300 else f"http_{response.status}"
        except (OSError, urllib.error.URLError) as error:
            result["health"] = f"unavailable:{type(error).__name__}"
    print(json.dumps(result, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
