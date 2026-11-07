#!/usr/bin/env python3
"""Check release sidecars against Rust source; no network or transactions."""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONFIG = ROOT / "config"
SOURCE = ROOT / "contracts/rosca/src"


def load(name):
    return json.loads((CONFIG / name).read_text())


def parts(value):
    result, start, depth = [], 0, 0
    for index, char in enumerate(value):
        depth += (char in "<(") - (char in ">)")
        if char == "," and depth == 0:
            result.append(value[start:index].strip())
            start = index + 1
    if value[start:].strip():
        result.append(value[start:].strip())
    return result


def main():
    records = {}
    for file in SOURCE.glob("*.rs"):
        text = file.read_text()
        for match in re.finditer(r"crate::compact_record!\s*\{\s*(?:#\[[^\n]+\]\s*)*pub struct (\w+)\s*\{([^{}]+)\}", text):
            fields = []
            for item in parts(re.sub(r"//[^\n]*", "", match[2])):
                name, field_type = item.strip().removeprefix("pub ").split(":", 1)
                fields.append({"name": name.strip(), "type": re.sub(r"\s+", " ", field_type.strip())})
            records[match[1]] = fields
    if records != load("record-schemas.json"):
        raise ValueError("record schema sidecar differs from Rust positional storage")
    source = (SOURCE / "lib.rs").read_text()
    aliases, results = load("abi-aliases.json"), load("abi-results.json")
    for enum_name, entrypoint in (("ReadRequest", "read"), ("MaintenanceRequest", "maintain")):
        body = re.search(r"pub enum " + enum_name + r"\s*\{(.*?)\n\}", source, re.S)[1]
        variants = parts(body)
        selected = {alias["variant"]: alias for alias in aliases.values() if alias["entrypoint"] == entrypoint}
        if len(selected) != len(variants):
            raise ValueError("alias selector count differs from Rust requests")
        for selector, variant in enumerate(variants):
            match = re.fullmatch(r"(\w+)(?:\((.*)\))?", variant, re.S)
            alias = selected[match[1]]
            types = parts(match[2] or "")
            if alias["selector"] != selector or alias["argument_types"] != types or len(alias["arguments"]) != len(types):
                raise ValueError("alias selector or arguments differ from Rust request")
    for name, alias in aliases.items():
        if alias["entrypoint"] == "read" and results[name] != alias["response_type"]:
            raise ValueError("read response schemas disagree")
    errors = dict((name, int(code)) for name, code in re.findall(r"^    (\w+) = (\d+),", (SOURCE / "error.rs").read_text(), re.M))
    if errors != load("error-codes.json"):
        raise ValueError("numeric error sidecar differs from Rust errors")
    print(f"ABI sidecars match: {len(records)} records, {len(aliases)} aliases, {len(errors)} errors")


if __name__ == "__main__":
    main()
