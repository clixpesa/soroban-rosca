#!/usr/bin/env python3
"""Public-data RoSCA operator journal and unsigned transaction planner.

Python 3.11+, standard library only. This program has no signing or transaction
submission path. Commands are emitted as argv arrays, never executed by a shell.
Event ingestion calls only read-only RPC methods. Financial decisions stay in
the contract; this journal cannot certify complete onchain funding membership.
"""

from __future__ import annotations

import argparse
import base64
import binascii
import datetime as dt
import hashlib
import json
import re
import sqlite3
import struct
import sys
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any

TESTNET_PASSPHRASE = "Test SDF Network ; September 2015"
USDC_ISSUER = "GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5"
SECONDS_PER_DAY = 86_400
READ_RPC_METHODS = frozenset({"getEvents", "getLatestLedger", "getTransaction", "getVersionInfo", "getNetwork"})
IDENTIFIER = re.compile(r"^[a-z][a-z0-9_]{0,31}$")
HEX32 = re.compile(r"^[0-9a-f]{64}$")


def canonical(value: Any) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True)


def digest(value: Any) -> str:
    return hashlib.sha256(canonical(value).encode()).hexdigest()


def public_address(value: str, kind: str) -> str:
    """Validate StrKey version, length, and checksum; accept no secret aliases."""
    if not isinstance(value, str) or not re.fullmatch(r"[A-Z2-7]{56}", value):
        raise ValueError(f"expected a public {kind} address")
    raw = base64.b32decode(value)
    version = {"account": 48, "contract": 16}[kind]
    if raw[0] != version or raw[-2:] != struct.pack("<H", binascii.crc_hqx(raw[:-2], 0)):
        raise ValueError(f"invalid public {kind} StrKey")
    return value


def encode_address(payload: bytes, version: int = 16) -> str:
    raw = bytes([version]) + payload
    return base64.b32encode(raw + struct.pack("<H", binascii.crc_hqx(raw, 0))).decode()


def usdc_sac() -> str:
    issuer = base64.b32decode(public_address(USDC_ISSUER, "account"))[1:33]
    # HashIDPreimage::ENVELOPE_TYPE_CONTRACT_ID, FromAsset, CreditAlphanum4,
    # asset code, and AccountID::PUBLIC_KEY_TYPE_ED25519. No network I/O.
    preimage = struct.pack(">I", 8) + hashlib.sha256(TESTNET_PASSPHRASE.encode()).digest()
    preimage += struct.pack(">II", 1, 1) + b"USDC" + struct.pack(">I", 0) + issuer
    return encode_address(hashlib.sha256(preimage).digest())


def contract_id(deployer: str, salt: str) -> str:
    """Derive FromAddress contract identity, without account/network access."""
    account = base64.b32decode(public_address(deployer, "account"))[1:33]
    if not HEX32.fullmatch(salt):
        raise ValueError("deployment salt must be 32-byte lowercase hexadecimal")
    preimage = struct.pack(">I", 8) + hashlib.sha256(TESTNET_PASSPHRASE.encode()).digest()
    preimage += struct.pack(">III", 0, 0, 0) + account + bytes.fromhex(salt)
    return encode_address(hashlib.sha256(preimage).digest())


def integer(value: Any, label: str, minimum: int = 0) -> int:
    if isinstance(value, bool) or not isinstance(value, (str, int)):
        raise ValueError(f"{label} must be an integer")
    if isinstance(value, str) and not re.fullmatch(r"-?[0-9]+", value):
        raise ValueError(f"{label} must be an integer")
    result = int(value)
    if result < minimum:
        raise ValueError(f"{label} is below {minimum}")
    return result


def load_json(path: str | Path) -> Any:
    with open(path, encoding="utf8") as source:
        return json.load(source)


def timestamp(value: str) -> int:
    parsed = dt.datetime.fromisoformat(value.replace("Z", "+00:00"))
    if parsed.tzinfo is None:
        raise ValueError("timestamp needs an explicit UTC offset")
    if parsed.microsecond:
        raise ValueError("ledger timestamps use whole seconds")
    return int(parsed.timestamp())


def utc_date(value: str) -> dt.date:
    date = dt.date.fromisoformat(value)
    if date.day not in (1, 15):
        raise ValueError("cohort must be the 1st or 15th")
    return date


def shift_month(date: dt.date, delta: int) -> dt.date:
    index = date.year * 12 + date.month - 1 + delta
    return dt.date(index // 12, index % 12 + 1, 1)


def unix(date: dt.date) -> int:
    return int(dt.datetime.combine(date, dt.time(), dt.timezone.utc).timestamp())


def circle_calendar(cohort: dt.date, duration: int) -> dict[str, Any]:
    if cohort.day not in (1, 15) or duration not in (6, 10, 12):
        raise ValueError("unsupported cohort or duration")
    first = shift_month(cohort, 1 if cohort.day == 15 else 0)
    opening = shift_month(cohort, -1).replace(day=cohort.day)
    cutoff = first.replace(day=15 if cohort.day == 1 else 1)
    rounds = []
    for index in range(duration):
        nominal = shift_month(first, index)
        payout = nominal.replace(day=15 if cohort.day == 15 else 30) if nominal.month != 2 or cohort.day == 15 else shift_month(nominal, 1)
        rounds.append({"period": index + 1, "nominal_year": nominal.year, "nominal_month": nominal.month,
                       "contribution_deadline": unix(payout) - 172_800, "payout_at": unix(payout)})
    return {"cohort": {"year": cohort.year, "month": cohort.month, "day": cohort.day},
            "opens_at": unix(opening), "starts_at": unix(cohort), "join_cutoff": unix(cutoff),
            "exit_deadline": unix(cutoff) - 172_800, "rounds": rounds}


def successor(after: dt.date, now: int) -> dt.date:
    candidate = after.replace(day=15) if after.day == 1 else shift_month(after, 1)
    while circle_calendar(candidate, 6)["join_cutoff"] <= now:
        candidate = candidate.replace(day=15) if candidate.day == 1 else shift_month(candidate, 1)
    return candidate


def network_url(value: str) -> str:
    parsed = urllib.parse.urlsplit(value)
    if parsed.scheme != "https" or not parsed.hostname or parsed.username or parsed.password or parsed.query or parsed.fragment:
        raise ValueError("RPC URL must be public HTTPS without credentials, query, or fragment")
    return value


def validate_manifest(value: dict[str, Any], deployed: bool = True) -> dict[str, Any]:
    if value.get("schema_version") not in (1, 2, 3) or value.get("network") != "testnet":
        raise ValueError("only Testnet manifest schemas 1, 2 and 3 are supported")
    if value.get("network_passphrase") != TESTNET_PASSPHRASE:
        raise ValueError("unexpected Testnet passphrase")
    network_url(value["rpc_url"])
    if value.get("asset_issuer") != USDC_ISSUER or value.get("asset_contract") != usdc_sac():
        raise ValueError("manifest differs from the compiled Testnet USDC binding")
    roles = value["roles"]
    accounts = [public_address(roles[name], "account") for name in ("administrator_operator", "assessor", "guardian")]
    if len(set(accounts)) != 3:
        raise ValueError("three distinct role accounts are required")
    public_address(value["deployer"], "account")
    if deployed:
        public_address(value["contract_id"], "contract")
    if not HEX32.fullmatch(value.get("wasm_sha256", "")):
        raise ValueError("manifest needs the exact release WASM SHA-256")
    if value["schema_version"] >= 2:
        prefixes = ("core", "reserve", "loans") if value["schema_version"] == 3 else ("core", "reserve")
        identities = []
        for prefix in prefixes:
            expected = contract_id(value["deployer"], value[prefix + "_salt"])
            identity = value["contract_id" if prefix == "core" else prefix + "_id"]
            if identity != expected:
                raise ValueError(f"{prefix} identity does not match deployer and salt")
            identities.append(identity)
        if len(set(identities)) != len(identities):
            raise ValueError("release contracts must have distinct identities")
        if not HEX32.fullmatch(value.get("reserve_wasm_sha256", "")):
            raise ValueError("manifest needs the exact reserve WASM SHA-256")
        if value["schema_version"] == 3 and not HEX32.fullmatch(value.get("loans_wasm_sha256", "")):
            raise ValueError("manifest needs the exact loan-manager WASM SHA-256")
    return value


def deployment_draft(manifest: dict[str, Any], wasm: str, reserve_wasm: str, loans_wasm: str) -> dict[str, Any]:
    validate_manifest(manifest, deployed=False)
    if manifest["schema_version"] != 3:
        raise ValueError("fresh deployments require the three-contract schema 3")
    for name, expected in manifest.get("abi_sidecar_sha256", {}).items():
        if name not in ABI_SIDECARS or hashlib.sha256((CONFIG_ROOT / name).read_bytes()).hexdigest() != expected:
            raise ValueError("ABI sidecar differs from the reviewed release manifest")
    commands = []
    for prefix, path, hash_key in (("reserve", reserve_wasm, "reserve_wasm_sha256"), ("loans", loans_wasm, "loans_wasm_sha256"), ("core", wasm, "wasm_sha256")):
        artifact = Path(path).read_bytes()
        if len(artifact) > 131072 or hashlib.sha256(artifact).hexdigest() != manifest[hash_key]:
            raise ValueError(f"{prefix} WASM differs from reviewed hash or exceeds code-size limit")
        common = ["--rpc-url", manifest["rpc_url"], "--network-passphrase", TESTNET_PASSPHRASE,
                  "--source-account", manifest["deployer"], "--build-only", "--optimize=false"]
        upload = ["stellar", "contract", "upload", "--wasm", path, *common]
        argv = ["stellar", "contract", "deploy", "--wasm", path, "--optimize=false", "--rpc-url", manifest["rpc_url"],
                "--network-passphrase", TESTNET_PASSPHRASE, "--source-account", manifest["deployer"],
                "--salt", manifest[prefix + "_salt"], "--build-only", "--"]
        if prefix == "reserve":
            argv += ["--core", manifest["contract_id"], "--usdc", manifest["asset_contract"]]
        elif prefix == "loans":
            argv += ["--core", manifest["contract_id"]]
        else:
            argv += ["--operator", manifest["roles"]["administrator_operator"], "--assessor", manifest["roles"]["assessor"],
                     "--guardian", manifest["roles"]["guardian"], "--usdc", manifest["asset_contract"], "--reserve", manifest["reserve_id"],
                     "--loans", manifest["loans_id"]]
        commands.append({"contract": prefix, "expected_id": manifest["contract_id" if prefix == "core" else prefix + "_id"],
                         "wasm_sha256": manifest[hash_key], "upload_argv": upload, "argv": argv})
    return {"mode": "unsigned build only", "deployment_order": commands, "broadcast": False}


def abi_functions(spec: Any) -> dict[str, list[str]]:
    """Consume CLI `contract info interface --output json` SCSpecEntry output."""
    entries = spec if isinstance(spec, list) else spec.get("entries", [])
    result = {}
    for entry in entries:
        function = entry.get("function_v0", entry.get("functionV0"))
        if function:
            result[function["name"]] = [item["name"] for item in function["inputs"]]
    if not result:
        raise ValueError("no function_v0 entries found in exported contract interface")
    return result


CONFIG_ROOT = Path(__file__).resolve().parents[2] / "config"
ABI_SIDECARS = ("abi-aliases.json", "abi-results.json", "record-schemas.json", "event-schemas.json", "error-codes.json")


def event_contracts(manifest: dict[str, Any]) -> list[str]:
    result = [manifest["contract_id"]]
    if manifest["schema_version"] >= 2:
        result.append(manifest["reserve_id"])
    if manifest["schema_version"] == 3:
        result.append(manifest["loans_id"])
    return result


def compact_aliases() -> dict[str, Any]:
    return load_json(CONFIG_ROOT / "abi-aliases.json")


def typed_scval(value: Any, type_name: str) -> Any:
    """The pinned CLI parses Val inputs using stellar-xdr's tagged JSON."""
    if type_name in ("u32", "u64"):
        number = integer(value, type_name)
        return {type_name: number if type_name == "u32" else str(number)}
    if type_name == "BytesN<32>":
        if not isinstance(value, str) or not HEX32.fullmatch(value):
            raise ValueError("expected a 32-byte hexadecimal identity")
        return {"bytes": value}
    if type_name == "Address":
        kind = "account" if value.startswith("G") else "contract"
        return {"address": public_address(value, kind)}
    if type_name == "RefundBatchKey":
        case = enum_case(value)
        payload = value[case] if isinstance(value, dict) else value[1:]
        payload = payload[0] if isinstance(payload, list) else payload
        if case not in ("Normal", "Standalone"):
            raise ValueError("invalid refund batch kind")
        inner_type = "u64" if case == "Normal" else "BytesN<32>"
        return {"vec": [{"symbol": case}, typed_scval(payload, inner_type)]}
    raise ValueError(f"unsupported compact argument type {type_name}")


def decode_record(type_name: str, value: Any, schemas: dict[str, Any] | None = None) -> Any:
    schemas = schemas if schemas is not None else load_json(CONFIG_ROOT / "record-schemas.json")
    type_name = re.sub(r"(?:\w+::)+", "", type_name)
    if type_name in schemas:
        fields = schemas[type_name]
        if not isinstance(value, list) or len(value) != len(fields):
            raise ValueError(f"invalid positional {type_name} record")
        return {field["name"]: decode_record(field["type"], part, schemas) for field, part in zip(fields, value)}
    if type_name.startswith("Vec<") and type_name.endswith(">"):
        if not isinstance(value, list):
            raise ValueError("expected a vector")
        return [decode_record(type_name[4:-1].strip(), item, schemas) for item in value]
    if type_name.startswith("Option<") and type_name.endswith(">"):
        return None if value is None else decode_record(type_name[7:-1].strip(), value, schemas)
    if type_name.startswith("Map<") and type_name.endswith(">"):
        # Map keys are primitive months, periods, slots or public identities.
        inner = type_name[4:-1]
        depth = 0
        for index, char in enumerate(inner):
            depth += (char == "<") - (char == ">")
            if char == "," and depth == 0:
                subtype = inner[index + 1:].strip()
                break
        else:
            raise ValueError("invalid map type")
        if not isinstance(value, dict):
            raise ValueError("expected a map")
        return {key: decode_record(subtype, item, schemas) for key, item in value.items()}
    return value


def decode_response(function: str, value: Any) -> Any:
    results = load_json(CONFIG_ROOT / "abi-results.json")
    if function not in results:
        raise ValueError("unknown named response schema")
    return decode_record(results[function], value)


def invocation(manifest: dict[str, Any], source: str, function: str, arguments: dict[str, Any],
               abi: dict[str, list[str]], simulate: bool = False) -> list[str]:
    validate_manifest(manifest)
    public_address(source, "account")
    if function not in abi and function in compact_aliases():
        alias = compact_aliases()[function]
        if sorted(arguments) != sorted(alias["arguments"]):
            raise ValueError("arguments do not match compact named alias")
        encoded = [typed_scval(arguments[name], type_name) for name, type_name in zip(alias["arguments"], alias["argument_types"])]
        arguments = {"request": [{"u32": alias["selector"]}, *encoded, *(["void"] * (2 - len(encoded)))]}
        function = alias["entrypoint"]
    if function not in abi or sorted(arguments) != sorted(abi[function]):
        raise ValueError(f"arguments do not match release ABI for {function}")
    if not IDENTIFIER.fullmatch(function) or any(not IDENTIFIER.fullmatch(key) for key in arguments):
        raise ValueError("invalid contract function or argument identifier")
    argv = ["stellar", "contract", "invoke", "--id", manifest["contract_id"], "--rpc-url", manifest["rpc_url"],
            "--network-passphrase", TESTNET_PASSPHRASE, "--source-account", source,
            "--send=no" if simulate else "--build-only", "--", function]
    for key in abi[function]:
        value = arguments[key]
        if isinstance(value, bool):
            argument = "true" if value else "false"
        elif isinstance(value, (dict, list)) or value is None:
            argument = canonical(value)
        else:
            argument = str(value)
        # CLI implicit argument names are the exact names from the contract spec.
        argv.extend(["--" + key, argument])
    return argv


class Journal:
    def __init__(self, path: str | Path, manifest: dict[str, Any]):
        validate_manifest(manifest)
        self.manifest = manifest
        self.db = sqlite3.connect(path)
        self.db.row_factory = sqlite3.Row
        self.db.execute("PRAGMA journal_mode=WAL")
        self.db.executescript("""
            CREATE TABLE IF NOT EXISTS metadata (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS jobs (
                id TEXT PRIMARY KEY, identity TEXT UNIQUE NOT NULL, payload TEXT NOT NULL,
                due_at INTEGER NOT NULL, economic_at INTEGER NOT NULL, state TEXT NOT NULL DEFAULT 'pending',
                attempts INTEGER NOT NULL DEFAULT 0, retry_at INTEGER NOT NULL DEFAULT 0,
                tx_hash TEXT, last_result TEXT);
            CREATE TABLE IF NOT EXISTS attempts (
                job_id TEXT NOT NULL, attempt INTEGER NOT NULL, at INTEGER NOT NULL, outcome TEXT NOT NULL,
                PRIMARY KEY(job_id, attempt));
            CREATE TABLE IF NOT EXISTS events (
                id TEXT PRIMARY KEY, ledger INTEGER NOT NULL, tx_hash TEXT, payload TEXT NOT NULL);
            """)
        binding = canonical({"network": manifest["network"], "contract_id": manifest["contract_id"],
                             "wasm_sha256": manifest["wasm_sha256"], "rpc_url": manifest["rpc_url"],
                             "reserve_id": manifest.get("reserve_id"),
                             "reserve_wasm_sha256": manifest.get("reserve_wasm_sha256"),
                             **({"loans_id": manifest["loans_id"], "loans_wasm_sha256": manifest["loans_wasm_sha256"]}
                                if manifest["schema_version"] == 3 else {})})
        existing = self.meta("binding")
        if existing and existing != binding:
            self.db.close()
            raise ValueError("journal belongs to a different network, contract, artifact, or RPC; use a fresh journal")
        self.set_meta("binding", binding)
        self.db.commit()

    def close(self) -> None:
        self.db.close()

    def meta(self, key: str) -> str | None:
        row = self.db.execute("SELECT value FROM metadata WHERE key=?", (key,)).fetchone()
        return row[0] if row else None

    def set_meta(self, key: str, value: str) -> None:
        self.db.execute("INSERT INTO metadata VALUES (?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value", (key, value))

    def enqueue(self, action: dict[str, Any], abi: dict[str, list[str]]) -> str:
        for name in ("key", "kind", "function", "source", "arguments", "due_at", "economic_at"):
            if name not in action:
                raise ValueError(f"action is missing {name}")
        due_at = integer(action["due_at"], "due_at")
        economic_at = integer(action["economic_at"], "economic_at")
        invocation(self.manifest, action["source"], action["function"], action["arguments"], abi)
        identity = canonical([self.manifest["network"], self.manifest["contract_id"], action["kind"], action["key"]])
        job_id = digest(["rosca-operator-job-v1", identity])
        payload = canonical(action)
        with self.db:
            self.db.execute("INSERT OR IGNORE INTO jobs(id,identity,payload,due_at,economic_at) VALUES (?,?,?,?,?)",
                            (job_id, identity, payload, due_at, economic_at))
            existing = self.db.execute("SELECT payload FROM jobs WHERE identity=?", (identity,)).fetchone()
            if existing[0] != payload:
                raise ValueError("conflicting retry: an existing job identity has different arguments or dates")
        return job_id

    def due(self, now: int, limit: int = 100) -> list[dict[str, Any]]:
        if not 1 <= limit <= 1000:
            raise ValueError("limit must be between 1 and 1000")
        rows = self.db.execute("SELECT * FROM jobs WHERE state='pending' AND due_at<=? AND retry_at<=? ORDER BY economic_at,id LIMIT ?",
                               (now, now, limit)).fetchall()
        return [dict(row) | {"payload": json.loads(row["payload"])} for row in rows]

    def attempt(self, job_id: str, now: int, outcome: str) -> None:
        if outcome not in ("drafted", "simulation_failed", "external_submission_failed"):
            raise ValueError("unsupported attempt outcome")
        row = self.db.execute("SELECT * FROM jobs WHERE id=?", (job_id,)).fetchone()
        if not row or row["state"] != "pending" or row["due_at"] > now or row["retry_at"] > now:
            raise ValueError("job is missing, not pending, or not due")
        attempt = row["attempts"] + 1
        retry_at = now + min(3600, 15 * 2 ** min(attempt - 1, 8))
        with self.db:
            self.db.execute("INSERT INTO attempts VALUES (?,?,?,?)", (job_id, attempt, now, outcome))
            self.db.execute("UPDATE jobs SET attempts=?,retry_at=?,last_result=? WHERE id=?", (attempt, retry_at, outcome, job_id))

    def observe(self, job_id: str, tx_hash: str, outcome: str) -> None:
        """Journal the external operator's observation; not cryptographic proof."""
        if outcome not in ("succeeded", "failed") or not HEX32.fullmatch(tx_hash):
            raise ValueError("observation needs a transaction hash and succeeded/failed outcome")
        row = self.db.execute("SELECT state,tx_hash,last_result,payload FROM jobs WHERE id=?", (job_id,)).fetchone()
        if not row:
            raise ValueError("job not found")
        if row["state"] == "operator_observed_success":
            if row["tx_hash"] == tx_hash and outcome == "succeeded":
                return
            raise ValueError("successful observation is immutable; reconcile a disagreement separately")
        kind = json.loads(row["payload"])["kind"]
        # A successful funding transaction can still leave the full group short.
        # Keep it pending until refreshed contract views establish its goal.
        partial_goal = kind in ("group_funding", "refund_funding")
        state = "operator_observed_success" if outcome == "succeeded" and not partial_goal else "pending"
        with self.db:
            self.db.execute("UPDATE jobs SET state=?,tx_hash=?,last_result=? WHERE id=?",
                            (state, tx_hash, "external_operator_" + outcome + ("_refresh_required" if partial_goal else ""), job_id))

    def retire_from_views(self, identities: list[dict[str, str]]) -> int:
        """Stop obsolete local jobs based on an external view observation.

        This changes no contract state and is deliberately not labeled success.
        Never retire a group merely because one circle was cancelled.
        """
        retired = 0
        with self.db:
            for item in identities:
                identity = canonical([self.manifest["network"], self.manifest["contract_id"], item["kind"], item["key"]])
                retired += self.db.execute("UPDATE jobs SET state='operator_view_obsolete',last_result='view_observation' WHERE identity=? AND state='pending'",
                                            (identity,)).rowcount
        return retired

    def ingest_page(self, page: dict[str, Any], requested_start: int | None) -> dict[str, Any]:
        latest = integer(page["latestLedger"], "latestLedger", 1)
        previous = integer(self.meta("event_latest_ledger") or 0, "previous latest ledger")
        if latest < previous:
            raise ValueError("ledger regression/Testnet reset detected; preserve this journal and start a new deployment journal")
        oldest = page.get("oldestLedger")
        # A missing coverage bound is reported as unknown, never complete.
        floor = requested_start if requested_start is not None else int(self.meta("event_last_event_ledger") or 0)
        if oldest is not None and floor and integer(oldest, "oldestLedger") > floor:
            raise ValueError("possible event-retention gap: stop, recover history, and reconcile contract views")
        inserted = 0
        last_event_ledger = integer(self.meta("event_last_event_ledger") or floor, "last event ledger")
        with self.db:
            for event in page.get("events", []):
                if event.get("contractId") not in event_contracts(self.manifest) or event.get("inSuccessfulContractCall") is not True:
                    continue
                event_id = event["id"]
                if not isinstance(event_id, str) or len(event_id) > 256:
                    raise ValueError("invalid event identity")
                event_ledger = integer(event["ledger"], "event ledger", 1)
                if event_ledger > latest:
                    raise ValueError("event ledger is ahead of latestLedger")
                payload = canonical(event)
                previous_event = self.db.execute("SELECT payload FROM events WHERE id=?", (event_id,)).fetchone()
                if previous_event and previous_event[0] != payload:
                    raise ValueError("event identity reused with conflicting content")
                inserted += self.db.execute("INSERT OR IGNORE INTO events VALUES (?,?,?,?)",
                                            (event_id, event_ledger, event.get("txHash"), payload)).rowcount
                last_event_ledger = max(last_event_ledger, event_ledger)
            cursor = page.get("cursor")
            if cursor is not None:
                self.set_meta("event_cursor", str(cursor))
            self.set_meta("event_latest_ledger", str(latest))
            self.set_meta("event_last_event_ledger", str(last_event_ledger))
        return {"events_inserted": inserted, "latest_ledger_observed": latest, "cursor": cursor,
                "coverage": "provider-page-only; reconcile persistent contract views", "oldest_ledger": oldest}


def rpc(url: str, method: str, params: dict[str, Any]) -> Any:
    if method not in READ_RPC_METHODS:
        raise ValueError("RPC method is outside the read-only allowlist")
    request = urllib.request.Request(network_url(url), canonical({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode(),
                                     headers={"Content-Type": "application/json", "Accept": "application/json",
                                              "User-Agent": "rosca-ops/1.0"}, method="POST")
    with urllib.request.urlopen(request, timeout=30) as response:
        result = json.load(response)
    if "error" in result:
        # Do not echo potentially credential-bearing provider error content.
        raise ValueError(f"read-only RPC {method} failed; inspect the provider separately")
    return result["result"]


def seed_actions(manifest: dict[str, Any], cohort: dt.date, namespace: str) -> list[dict[str, Any]]:
    validate_manifest(manifest)
    actions = []
    for duration in (6, 10, 12):
        for dollars in (180, 240, 300):
            key = f"{namespace}:{cohort.isoformat()}:{duration}:{dollars}"
            calendar = circle_calendar(cohort, duration)
            circle_id = digest(["rosca-circle-v1", manifest["network"], manifest["contract_id"], key])
            actions.append({"kind": "seed_circle", "key": key, "source": manifest["roles"]["administrator_operator"],
                            "function": "create_circle", "arguments": {"id": circle_id, "request": {
                                "duration_months": duration, "payout_amount": str(dollars * 10_000_000), "cohort": calendar["cohort"]}},
                            "due_at": calendar["opens_at"], "economic_at": calendar["starts_at"]})
    return actions


def enum_case(value: Any) -> str:
    if isinstance(value, str):
        return value
    if isinstance(value, list) and value and isinstance(value[0], str):
        return value[0]
    if isinstance(value, dict) and len(value) == 1:
        return next(iter(value))
    raise ValueError("unrecognized enum representation in public view export")


def plan_actions(manifest: dict[str, Any], snapshot: dict[str, Any],
                 abi: dict[str, list[str]]) -> dict[str, Any]:
    """Plan from exported public views. Contract indexes retain authority.

    snapshots carry circles [{circle, roster, activation?, enrollments?:
    [{record, arrears?, loan?}]}] and groups [FundingGroup]. A subsequent export
    advances discovery/funding cursors without rewriting prior jobs or clocks.
    """
    validate_manifest(manifest)
    if snapshot.get("contract_id") != manifest["contract_id"] or snapshot.get("network") != "testnet":
        raise ValueError("snapshot and manifest network/contract differ")
    if snapshot.get("roles") != manifest["roles"]:
        raise ValueError("refresh the manifest from current roles before planning")
    now = integer(snapshot["ledger_timestamp"], "ledger_timestamp")
    source = manifest["roles"]["administrator_operator"]
    actions, warnings, retire, refresh_at = [], [], [], []

    def add(kind: str, key: str, function: str, arguments: dict[str, Any], due: int, economic: int) -> None:
        if function not in abi and function not in compact_aliases():
            warnings.append(f"{function} unavailable in release ABI; {kind}:{key} needs manual review")
            return
        # Fail rather than silently constructing a guessed method signature.
        invocation(manifest, source, function, arguments, abi)
        actions.append({"kind": kind, "key": key, "source": source, "function": function,
                        "arguments": arguments, "due_at": due, "economic_at": economic})

    def enrollment_argument(function: str, enrollment_id: str) -> dict[str, str]:
        fields = abi.get(function, [])
        if fields not in (["id"], ["enrollment_id"]):
            raise ValueError(f"unsupported release ABI for {function}")
        return {fields[0]: enrollment_id}

    deadlines: dict[int, int] = {}
    for entry in snapshot.get("circles", []):
        circle = entry["circle"]
        circle_id = circle["id"]
        roster = entry["roster"]
        cancelled = roster["cancelled"]
        cutoff = integer(circle["calendar"]["join_cutoff"], "join cutoff")
        slots = roster["slots"]
        vacancies = len(circle["slots"]) - len(slots)
        if cancelled:
            retire.append({"kind": "cutoff", "key": circle_id})
            for dates in circle["calendar"]["rounds"]:
                retire.append({"kind": "payout", "key": f"{circle_id}:{dates['period']}"})
            continue
        if entry.get("activation") is None:
            if now < cutoff:
                # Actual cutoff membership is unknowable before the cutoff.
                # Do not persist a premature cancellation/activation choice.
                refresh_at.append(cutoff)
            elif vacancies >= 3:
                add("cutoff", circle_id, "cancel_underfilled", {"circle_id": circle_id, "by": source}, cutoff, cutoff)
            else:
                add("cutoff", circle_id, "activate_circle", {"circle_id": circle_id}, cutoff, cutoff)
            continue
        for round_dates in circle["calendar"]["rounds"]:
            deadline = integer(round_dates["contribution_deadline"], "deadline")
            payout_at = integer(round_dates["payout_at"], "payout_at")
            period = integer(round_dates["period"], "period", 1)
            deadlines[deadline] = payout_at
            add("payout", f"{circle_id}:{period}", "execute_payout", {"circle_id": circle_id, "period": period}, payout_at, payout_at)
        for member in entry.get("enrollments", []):
            record = member["record"]
            if enum_case(record["status"]) != "Enrolled":
                continue
            enrollment_id = record["id"]
            arrears = member.get("arrears", {})
            # A boundary identity changes only when economic time advances.
            elapsed = [dates for dates in circle["calendar"]["rounds"] if integer(dates["contribution_deadline"], "deadline") < now]
            if elapsed:
                boundary = integer(elapsed[-1]["contribution_deadline"], "deadline")
                add("arrears", f"{enrollment_id}:{boundary}", "process_arrears", enrollment_argument("process_arrears", enrollment_id), boundary + 1, boundary)
            for episode in arrears.get("episodes", []):
                if enum_case(episode["status"]) != "Open":
                    continue
                default_at = integer(episode["default_at"], "default_at")
                add("formal_default", f"{enrollment_id}:{default_at}", "process_default", enrollment_argument("process_default", enrollment_id), default_at + 1, default_at)
                starts_at = integer(episode.get("daily_starts_at", 0), "daily_starts_at")
                completed = min(30, max(0, (now - starts_at) // SECONDS_PER_DAY)) if starts_at else 0
                if completed > integer(episode.get("daily_days", 0), "daily_days"):
                    day_at = starts_at + completed * SECONDS_PER_DAY
                    add("daily_charges", f"{enrollment_id}:{default_at}:{completed}", "process_arrears", enrollment_argument("process_arrears", enrollment_id), day_at, day_at)
            loan = member.get("loan")
            default = member.get("default")
            if loan or default:
                start = integer((loan or default)["default_at"], "default_at")
                periods = integer(loan.get("periods", 0), "loan periods") if loan else 0
                started = (now - start) // (30 * SECONDS_PER_DAY) + 1 if now > start else 0
                if periods < started:
                    boundary = start + periods * 30 * SECONDS_PER_DAY
                    add("loan_accrual", f"{enrollment_id}:{periods}", "process_loan",
                        {"enrollment_id": enrollment_id, "limit": 24}, max(start + 1, boundary), boundary)

    group_map = {integer(group["deadline"], "group deadline"): group for group in snapshot.get("groups", [])}
    for deadline, payout_at in sorted(deadlines.items()):
        group = group_map.get(deadline)
        if group is None or not group["complete"]:
            cursor = integer(group["cursor"], "group cursor") if group else 0
            add("group_discovery", f"{deadline}:{cursor}", "discover_group", {"deadline": deadline, "limit": 4}, deadline + 1, deadline)
        else:
            for index in range(integer(group["count"], "group count")):
                if group.get("funded_circles") == group["count"]:
                    retire.append({"kind": "group_funding", "key": f"{deadline}:{index}"})
                else:
                    add("group_funding", f"{deadline}:{index}", "fund_group_circle", {"deadline": deadline, "index": index}, deadline + 1, deadline)

    batches = snapshot.get("refund_batches", [])
    def batch_arguments(key: Any) -> tuple[str, dict[str, Any]]:
        case = enum_case(key)
        raw = key[case] if isinstance(key, dict) else key[1:]
        value = raw[0] if isinstance(raw, list) else raw
        if case == "Normal":
            return "discover_refunds", {"deadline": integer(value, "refund deadline"), "limit": 4}
        if case == "Standalone":
            if not HEX32.fullmatch(value):
                raise ValueError("standalone refund identity must be 32-byte hex")
            return "discover_refund_only", {"id": value, "limit": 4}
        raise ValueError("unknown refund batch kind")

    seen_normal = set()
    active_batch = False
    for batch in batches:
        key, stage = batch["key"], enum_case(batch["stage"])
        function, arguments = batch_arguments(key)
        if function == "discover_refunds":
            seen_normal.add(arguments["deadline"])
        identity = digest(key)
        economic = integer(batch["snapshot_at"], "refund snapshot")
        if stage not in ("Complete", "NormalAvailable"):
            active_batch = True
            cursor = [batch.get(field, 0) for field in ("catch_up_cursor", "catch_up_slot", "default_cursor", "candidate_cursor", "assignment_cursor")]
            add("refund_discovery", identity + ":" + digest([stage, cursor]), function, arguments, economic, economic)
        elif stage == "Complete":
            effective = integer(batch["required"], "refund requirement") - integer(batch.get("cancelled", 0), "cancelled refunds")
            if integer(batch["reserved"], "reserved refunds") < effective:
                add("refund_funding", identity, "fund_refunds", {"key": key}, economic, economic)
            else:
                retire.append({"kind": "refund_funding", "key": identity})
                settled = {item["enrollment_id"] for item in snapshot.get("default_refund_receipts", [])}
                assignments = [item for item in snapshot.get("refund_assignments", []) if item["batch"] == key]
                for assignment in assignments:
                    if assignment["enrollment_id"] not in settled:
                        index = integer(assignment["index"], "refund index")
                        add("refund_settlement", f"{identity}:{index}", "settle_default_refund", {"key": key, "index": index}, economic, economic)

    if not active_batch:
        for deadline, group in sorted(group_map.items()):
            if group["complete"] and deadline not in seen_normal:
                add("refund_discovery", f"normal:{deadline}:initial", "discover_refunds", {"deadline": deadline, "limit": 4}, deadline + 1, deadline)
        assigned = {item["enrollment_id"] for item in snapshot.get("refund_assignments", [])}
        unassigned = sorted(item["enrollment_id"] for item in snapshot.get("default_records", [])
                            if item["pre_payout"] and integer(item["refund_amount"], "refund amount") > 0 and item["enrollment_id"] not in assigned)
        if unassigned:
            request_id = digest(["rosca-refund-only-v1", manifest["contract_id"], unassigned])
            known = any(enum_case(b["key"]) == "Standalone" and batch_arguments(b["key"])[1]["id"] == request_id for b in batches)
            if not known:
                economic = min(integer(item["default_at"], "default_at") for item in snapshot["default_records"] if item["enrollment_id"] in unassigned)
                add("refund_discovery", "standalone:" + request_id, "discover_refund_only", {"id": request_id, "limit": 4}, economic + 1, economic)

    for action in snapshot.get("extra_actions", []):
        # Explicit public loan/refund/TTL action lists are also validated against
        # the release ABI; no private keys, identities, or shell text are used.
        invocation(manifest, action["source"], action["function"], action["arguments"], abi)
        actions.append(action)
    return {"actions": actions, "warnings": sorted(set(warnings)), "retire": retire, "refresh_at": sorted(set(refresh_at)), "as_of_ledger": snapshot.get("ledger"),
            "registry_complete_claimed_by_exporter": snapshot.get("registry_complete", False),
            "limits": "Onchain indexes and guards decide membership and financial eligibility. Refresh views after each bounded batch."}


def reconcile(snapshot: dict[str, Any]) -> dict[str, Any]:
    """Check exported public views without treating receivables as spendable cash."""
    custody = snapshot["custody"]
    accounting = custody["accounting"]
    buckets = ("payout_cash", "pool_cash", "reward_reserved_cash", "refund_reserved_cash")
    cash_sum = sum(integer(accounting[key], key) for key in buckets)
    controlled = integer(accounting["controlled_cash"], "controlled_cash")
    actual = integer(custody["actual_token_balance"], "actual_token_balance")
    alerts = []
    if cash_sum != controlled:
        alerts.append({"kind": "cash_ledger_mismatch", "controlled_cash": controlled, "bucket_sum": cash_sum})
    if actual < controlled:
        alerts.append({"kind": "backing_shortfall", "atomic_amount": controlled - actual})
    groups = snapshot.get("groups", [])
    for group in groups:
        if "shortfall" in group:
            shortfall = integer(group["shortfall"], "group shortfall")
        elif "pool_required" in group:
            shortfall = max(0, integer(group["pool_required"], "pool_required") - integer(accounting["pool_cash"], "pool_cash"))
        else:
            alerts.append({"kind": "group_shortfall_unknown", "group": group.get("id", group.get("deadline"))})
            continue
        if shortfall:
            alerts.append({"kind": "group_shortfall", "group": group.get("id", group.get("deadline")), "atomic_amount": shortfall,
                           "original_payout_at": group.get("payout_at"), "late": bool(group.get("late", False))})
    return {"source": "operator-exported contract views", "as_of_ledger": snapshot.get("ledger"),
            "financial_complete": False, "controlled_cash": controlled, "actual_token_balance": actual,
            "unallocated_cash": max(0, actual - controlled), "cash_buckets": {key: accounting[key] for key in buckets},
            "noncash": {key: accounting.get(key, "not exported") for key in ("advance_receivable", "unpaid_fee_receivable")},
            "groups": groups, "arrears": snapshot.get("arrears", []), "refunds": snapshot.get("refunds", []),
            "loans": snapshot.get("loans", []), "alerts": alerts,
            "limits": "Export/index completeness is not an onchain settlement guard; refresh complete registry/cursor views before acting."}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    seed = commands.add_parser("seed", help="draft all nine launch circle requests")
    seed.add_argument("--manifest", required=True)
    seed.add_argument("--cohort", type=utc_date, required=True)
    seed.add_argument("--namespace", required=True, help="public opaque deployment/request namespace")
    next_cohort = commands.add_parser("successor", help="next cohort strictly after another cohort with join cutoff still open")
    next_cohort.add_argument("--after", type=utc_date, required=True)
    next_cohort.add_argument("--now", type=timestamp, required=True, help="observed ledger time with UTC offset")
    next_cohort.add_argument("--duration", type=int, choices=(6, 10, 12), default=6)
    args_cmd = commands.add_parser("request", help="validate against release ABI and draft unsigned invocation argv")
    args_cmd.add_argument("--manifest", required=True)
    args_cmd.add_argument("--abi", required=True)
    args_cmd.add_argument("--source", required=True, help="public G address only")
    args_cmd.add_argument("--function", required=True)
    args_cmd.add_argument("--arguments", required=True, help="JSON file containing only public contract arguments")
    args_cmd.add_argument("--simulate", action="store_true", help="emit --send=no instead of --build-only")
    identity_cmd = commands.add_parser("request-id", help="derive a stable, domain-separated request identity")
    identity_cmd.add_argument("--manifest", required=True)
    identity_cmd.add_argument("--scope", required=True)
    identity_cmd.add_argument("--key", required=True, help="public opaque business request reference; reuse for retries")
    deploy = commands.add_parser("deploy-draft", help="prepare exact unsigned fresh deployment argv; never execute")
    deploy.add_argument("--manifest", required=True)
    deploy.add_argument("--wasm", required=True)
    deploy.add_argument("--reserve-wasm", required=True)
    deploy.add_argument("--loans-wasm", required=True)
    queue = commands.add_parser("queue", help="persist exact action identities and original timestamps")
    queue.add_argument("--manifest", required=True)
    queue.add_argument("--abi", required=True)
    queue.add_argument("--actions", required=True)
    queue.add_argument("--db", required=True)
    plan = commands.add_parser("plan", help="derive lifecycle jobs from an exported public contract-view snapshot")
    plan.add_argument("--manifest", required=True)
    plan.add_argument("--abi", required=True)
    plan.add_argument("--snapshot", required=True)
    due = commands.add_parser("due", help="list due work; never advance dates after downtime")
    due.add_argument("--manifest", required=True)
    due.add_argument("--db", required=True)
    due.add_argument("--now", type=timestamp, required=True)
    due.add_argument("--limit", type=int, default=100)
    attempt = commands.add_parser("attempt", help="persist a draft or failed external attempt with bounded backoff")
    attempt.add_argument("--manifest", required=True)
    attempt.add_argument("--db", required=True)
    attempt.add_argument("--job", required=True)
    attempt.add_argument("--now", type=timestamp, required=True)
    attempt.add_argument("--outcome", required=True, choices=("drafted", "simulation_failed", "external_submission_failed"))
    observe = commands.add_parser("observe", help="journal an external operator observation, not a verified chain result")
    observe.add_argument("--manifest", required=True)
    observe.add_argument("--db", required=True)
    observe.add_argument("--job", required=True)
    observe.add_argument("--tx", required=True)
    observe.add_argument("--outcome", required=True, choices=("succeeded", "failed"))
    events = commands.add_parser("events", help="ingest one bounded, read-only RPC event page")
    events.add_argument("--manifest", required=True)
    events.add_argument("--db", required=True)
    events.add_argument("--start-ledger", type=int)
    events.add_argument("--limit", type=int, default=100)
    decode = commands.add_parser("decode", help="decode a compact response using its named schema")
    decode.add_argument("--function", required=True)
    decode.add_argument("--input", required=True)
    report = commands.add_parser("report", help="reconcile exported custody and lifecycle views; emit JSON alerts")
    report.add_argument("--snapshot", required=True)
    manifest_cmd = commands.add_parser("manifest", help="hash a release artifact and prepare an undeployed public Testnet template")
    manifest_cmd.add_argument("--wasm", required=True)
    manifest_cmd.add_argument("--reserve-wasm", required=True)
    manifest_cmd.add_argument("--loans-wasm", required=True)
    manifest_cmd.add_argument("--roles", required=True, help="public role inventory JSON; never private identity files")
    manifest_cmd.add_argument("--namespace", required=True)
    manifest_cmd.add_argument("--commit", required=True)
    parsed = parser.parse_args(argv)
    journal = None
    try:
        if parsed.command == "decode":
            result = decode_response(parsed.function, load_json(parsed.input))
        elif parsed.command == "manifest":
            inventory = load_json(parsed.roles)
            salts = {prefix: digest(["rosca-testnet-deployment-v3", parsed.namespace, prefix]) for prefix in ("core", "reserve", "loans")}
            result = {"schema_version": 3, "network": "testnet", "network_passphrase": TESTNET_PASSPHRASE,
                      "rpc_url": "https://soroban-testnet.stellar.org", "asset_code": "USDC", "asset_issuer": USDC_ISSUER,
                      "asset_contract": usdc_sac(), "wasm_sha256": hashlib.sha256(Path(parsed.wasm).read_bytes()).hexdigest(),
                      "reserve_wasm_sha256": hashlib.sha256(Path(parsed.reserve_wasm).read_bytes()).hexdigest(),
                      "loans_wasm_sha256": hashlib.sha256(Path(parsed.loans_wasm).read_bytes()).hexdigest(),
                      "abi_sidecar_sha256": {name: hashlib.sha256((CONFIG_ROOT / name).read_bytes()).hexdigest() for name in ABI_SIDECARS},
                      "source_commit": parsed.commit, "contract_id": contract_id(inventory["deployer"], salts["core"]),
                      "reserve_id": contract_id(inventory["deployer"], salts["reserve"]),
                      "loans_id": contract_id(inventory["deployer"], salts["loans"]),
                      "core_salt": salts["core"], "reserve_salt": salts["reserve"], "loans_salt": salts["loans"],
                      "deployer": inventory["deployer"], "roles": inventory["roles"],
                      "release_status": "draft; local verification and specific deployment authorization required",
                      "deployment_authorization": "pending", "deployment_transactions": [],
                      "asset_reverification": "pending immediately before public Testnet deployment"}
            validate_manifest(result, deployed=False)
        elif parsed.command == "successor":
            selected = successor(parsed.after, parsed.now)
            result = {"cohort": selected.isoformat(), "calendar": circle_calendar(selected, parsed.duration),
                      "note": "Compare with the contract calendar view before external signing."}
        elif parsed.command == "report":
            result = reconcile(load_json(parsed.snapshot))
        elif parsed.command == "deploy-draft":
            result = deployment_draft(load_json(parsed.manifest), parsed.wasm, parsed.reserve_wasm, parsed.loans_wasm)
        else:
            manifest = validate_manifest(load_json(parsed.manifest))
            if parsed.command == "seed":
                result = seed_actions(manifest, parsed.cohort, parsed.namespace)
            elif parsed.command == "request-id":
                if not IDENTIFIER.fullmatch(parsed.scope):
                    raise ValueError("request scope must be an entrypoint-style identifier")
                result = {"request_id": digest(["rosca-request-v1", manifest["network"], manifest["contract_id"], parsed.scope, parsed.key]),
                          "scope": parsed.scope, "note": "Reuse this identity for the same request, including after uncertain submission."}
            elif parsed.command == "request":
                result = {"argv": invocation(manifest, parsed.source, parsed.function, load_json(parsed.arguments),
                                              abi_functions(load_json(parsed.abi)), parsed.simulate),
                          "mode": "simulation only" if parsed.simulate else "unsigned build only"}
            elif parsed.command == "plan":
                result = plan_actions(manifest, load_json(parsed.snapshot), abi_functions(load_json(parsed.abi)))
            else:
                journal = Journal(parsed.db, manifest)
                if parsed.command == "queue":
                    abi = abi_functions(load_json(parsed.abi))
                    actions = load_json(parsed.actions)
                    retire = []
                    if isinstance(actions, dict):
                        retire = actions.get("retire", [])
                        actions = actions["actions"]
                    result = {"jobs": [journal.enqueue(action, abi) for action in actions], "retired_from_operator_views": journal.retire_from_views(retire)}
                elif parsed.command == "due":
                    result = journal.due(parsed.now, parsed.limit)
                elif parsed.command == "attempt":
                    journal.attempt(parsed.job, parsed.now, parsed.outcome)
                    result = {"recorded": True, "broadcast": False}
                elif parsed.command == "observe":
                    journal.observe(parsed.job, parsed.tx, parsed.outcome)
                    result = {"recorded": "external operator observation", "chain_verified": False}
                elif parsed.command == "events":
                    if not 1 <= parsed.limit <= 1000:
                        raise ValueError("event limit must be between 1 and 1000")
                    cursor = journal.meta("event_cursor")
                    if cursor and parsed.start_ledger is not None:
                        raise ValueError("journal already has a cursor; do not override it with start-ledger")
                    if not cursor and (parsed.start_ledger is None or parsed.start_ledger < 1):
                        raise ValueError("first event query needs a positive start-ledger")
                    params = {"filters": [{"type": "contract", "contractIds": event_contracts(manifest)}],
                              "pagination": {"limit": parsed.limit}, "xdrFormat": "json"}
                    if cursor:
                        params["pagination"]["cursor"] = cursor
                    else:
                        params["startLedger"] = parsed.start_ledger
                    result = journal.ingest_page(rpc(manifest["rpc_url"], "getEvents", params), parsed.start_ledger)
        print(json.dumps(result, indent=2, sort_keys=True))
        return 0
    except (ValueError, KeyError, OSError, sqlite3.Error) as error:
        print(f"rosca-ops: {error}", file=sys.stderr)
        return 1
    finally:
        if journal:
            journal.close()


if __name__ == "__main__":
    raise SystemExit(main())
