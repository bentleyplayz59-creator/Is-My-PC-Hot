#!/usr/bin/env python3
"""Portable, dependency-free Linux status monitor for Is My PC Hot?."""
from __future__ import annotations

import argparse
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path
import time

THRESHOLDS = {"cpu": 92.0, "gpu": 90.0, "nvme": 70.0, "acpi": 80.0, "other": 85.0}
HYSTERESIS_C = 5.0

@dataclass(frozen=True)
class Reading:
    component: str
    celsius: float

def classify(name: str) -> str:
    value = name.lower()
    if any(word in value for word in ("nvme", "ssd", "drive", "storage")):
        return "nvme"
    if any(word in value for word in ("gpu", "amdgpu", "nouveau", "radeon", "i915", "xe")):
        return "gpu"
    if any(word in value for word in ("cpu", "coretemp", "k10temp", "zenpower", "package", "tctl", "tdie")):
        return "cpu"
    if "acpitz" in value or "thermal" in value:
        return "acpi"
    return "other"

def valid_temperature(value: float) -> bool:
    return value == value and 0.0 <= value <= 150.0 and value not in (float("inf"), float("-inf"))

def read_temperatures(root: Path = Path("/sys")) -> list[Reading]:
    readings: list[Reading] = []
    hwmon = root / "class/hwmon"
    if hwmon.is_dir():
        for device in hwmon.iterdir():
            name = ""
            try:
                name = (device / "name").read_text(encoding="utf-8").strip()
            except OSError:
                pass
            try:
                entries = list(device.iterdir())
            except OSError:
                continue
            for entry in entries:
                filename = entry.name
                if not (filename.startswith("temp") and filename.endswith("_input")):
                    continue
                try:
                    milli = float(entry.read_text(encoding="utf-8").strip())
                except (OSError, ValueError):
                    continue
                label_path = entry.with_name(filename[:-6] + "_label")
                try:
                    label = label_path.read_text(encoding="utf-8").strip()
                except OSError:
                    label = ""
                celsius = milli / 1000.0
                if valid_temperature(celsius):
                    readings.append(Reading(classify(name + " " + label), celsius))

    thermal = root / "class/thermal"
    if thermal.is_dir():
        try:
            zones = list(thermal.iterdir())
        except OSError:
            zones = []
        for zone in zones:
            if not zone.name.startswith("thermal_zone"):
                continue
            try:
                kind = (zone / "type").read_text(encoding="utf-8").strip()
                raw = float((zone / "temp").read_text(encoding="utf-8").strip())
            except (OSError, ValueError):
                continue
            celsius = raw / 1000.0 if abs(raw) > 1000.0 else raw
            if valid_temperature(celsius):
                readings.append(Reading(classify(kind), celsius))
    return readings

def is_hot(readings: list[Reading], was_hot: bool = False) -> bool:
    if not readings:
        return True
    for reading in readings:
        threshold = THRESHOLDS.get(reading.component, THRESHOLDS["other"])
        if reading.celsius >= threshold - (HYSTERESIS_C if was_hot else 0.0):
            return True
    return False

def main() -> int:
    parser = argparse.ArgumentParser(description="Conservative Linux hardware temperature indicator")
    parser.add_argument("--once", action="store_true", help="print one YES/NO result and stop")
    parser.add_argument("--cycles", type=int, default=0, help="stop after this many readings (0 means continuous)")
    parser.add_argument("--interval", type=float, default=2.0, help="seconds between readings (default: 2)")
    args = parser.parse_args()
    if args.interval < 0.05 or args.cycles < 0:
        parser.error("--interval must be at least 0.05 and --cycles cannot be negative")
    was_hot = False
    count = 0
    while True:
        started = time.monotonic()
        was_hot = is_hot(read_temperatures(), was_hot)
        status = "YES" if was_hot else "NO"
        if args.once:
            print(status)
        else:
            print(f"{datetime.now().astimezone().isoformat(timespec='seconds')} {status}", flush=True)
        count += 1
        if args.once or (args.cycles and count >= args.cycles):
            return 0
        time.sleep(max(0.0, args.interval - (time.monotonic() - started)))

if __name__ == "__main__":
    raise SystemExit(main())
