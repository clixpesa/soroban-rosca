#!/usr/bin/env python3
"""Explicit Testnet-only faucet rehearsal, using local Stellar CLI identities.

No key material is read by this script. Financial requests have stable IDs and
their public commands, results and confirmed transaction hashes are journaled.
The ordinary unsigned operator planner remains unchanged.
"""

import argparse
import datetime as dt
import decimal
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import urllib.request

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("rosca_ops", ROOT / "scripts/ops/rosca_ops.py")
ops = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ops)
MANIFEST = ROOT / "config/testnet-rehearsal-release.json"
JOURNAL = ROOT / "config/testnet-rehearsal-execution.json"
ACCOUNTS = ROOT / "config/testnet-smoke-accounts.json"
SCALE = 10_000_000


def now():
    return dt.datetime.now(dt.timezone.utc).isoformat()


def save(path, value):
    temporary = path.with_suffix(path.suffix + ".tmp")
    temporary.write_text(json.dumps(value, indent=2) + "\n")
    temporary.replace(path)


def fetch(url, body=None):
    headers = {"User-Agent": "stellar-cli/28.1.0"}
    if body is not None:
        headers["Content-Type"] = "application/json"
        body = json.dumps(body).encode()
    with urllib.request.urlopen(urllib.request.Request(url, data=body, headers=headers), timeout=45) as response:
        return json.load(response)


def native(value):
    """Normalize tagged ScVal JSON when the CLI returns an opaque Val."""
    if value == "void":
        return None
    if isinstance(value, list):
        return [native(part) for part in value]
    if isinstance(value, dict) and len(value) == 1:
        tag, part = next(iter(value.items()))
        if tag == "void":
            return None
        if tag == "vec":
            return [native(item) for item in part]
        if tag == "map":
            return {str(native(item["key"])): native(item["val"]) for item in part}
        if tag in ("i128", "u128") and isinstance(part, dict):
            return str(int(part["hi"]) * (1 << 64) + int(part["lo"]))
        if tag in ("bool", "u32", "i32", "u64", "i64", "i128", "u128", "address", "symbol", "string", "bytes"):
            return part
    return value


class Rehearsal:
    def __init__(self):
        self.manifest = ops.validate_manifest(ops.load_json(MANIFEST))
        if self.manifest.get("variant") != "isolated-testnet-rehearsal-18-usdc-six-months":
            raise ValueError("this runner requires the isolated $18 Testnet manifest")
        if self.manifest["rpc_url"] != "https://soroban-testnet.stellar.org":
            raise ValueError("unexpected public Testnet RPC")
        self.accounts = ops.load_json(ACCOUNTS)["accounts"]
        self.by_kind = {account["kind"]: account for account in self.accounts if account["kind"] != "member"}
        self.members = sorted((account for account in self.accounts if account["kind"] == "member"), key=lambda account: account["proposed_slot"])
        if [member["proposed_slot"] for member in self.members] != [2, 3, 4, 5, 6]:
            raise ValueError("the rehearsal requires exactly member slots 2 through 6")
        if len({account["public_address"] for account in self.accounts}) != len(self.accounts):
            raise ValueError("account inventory contains duplicate public addresses")
        self.abi = ops.abi_functions(ops.load_json(ROOT / "target/testnet-rehearsal/artifacts/interface.json"))
        self.journal = ops.load_json(JOURNAL) if JOURNAL.exists() else {"network": "testnet", "contract_id": self.manifest["contract_id"], "started_at": now(), "operations": {}, "observations": {}}
        if self.journal["contract_id"] != self.manifest["contract_id"]:
            raise ValueError("journal belongs to a different core")
        for path, expected in self.manifest["abi_sidecar_sha256"].items():
            if hashlib.sha256((ROOT / "config" / path).read_bytes()).hexdigest() != expected:
                raise ValueError("ABI sidecar changed since manifest preparation")

    def persist(self):
        self.journal["updated_at"] = now()
        save(JOURNAL, self.journal)

    def rpc(self, method, params=None):
        body = {"jsonrpc": "2.0", "id": 1, "method": method}
        if params is not None:
            body["params"] = params
        result = fetch(self.manifest["rpc_url"], body)
        if "error" in result:
            raise ValueError(result["error"])
        return result["result"]

    def identity(self, scope, key):
        return ops.digest(["rosca-request-v1", "testnet", self.manifest["contract_id"], scope, key])

    def balance(self, address):
        account = fetch("https://horizon-testnet.stellar.org/accounts/" + address)
        line = next(part for part in account["balances"] if part.get("asset_code") == "USDC" and part.get("asset_issuer") == ops.USDC_ISSUER)
        return int(decimal.Decimal(line["balance"]) * SCALE)

    def recovered(self, key, command, response=None):
        previous = self.journal["operations"].get(key)
        if not previous:
            return None
        if previous["argv"] != command:
            raise ValueError("immutable operation identity has different arguments")
        if previous.get("status") == "SUCCESS":
            return previous
        if previous.get("transaction_hash"):
            transaction = self.rpc("getTransaction", {"hash": previous["transaction_hash"]})
            status = transaction["status"]
            if status == "SUCCESS":
                try:
                    value = native(json.loads(previous["stdout"]))
                except json.JSONDecodeError:
                    value = previous["stdout"]
                previous["result"] = ops.decode_response(response, value) if response else value
                previous["transaction"] = {name: transaction[name] for name in ("status", "ledger", "createdAt", "applicationOrder") if name in transaction}
                previous["status"] = "SUCCESS"
                self.persist()
                return previous
            if status != "FAILED":
                raise RuntimeError("prior transaction has uncertain status; refusing automatic resubmission")
        elif previous.get("timed_out"):
            raise RuntimeError("a prior CLI timeout needs onchain reconciliation before any resubmission")
        return None

    def command(self, key, command, mutate=False, response=None, expect_error=None):
        previous = self.recovered(key, command, response) if mutate else None
        if previous:
            return previous["result"]
        record = {"argv": command, "started_at": now()}
        try:
            result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=180)
        except subprocess.TimeoutExpired as error:
            def text(part):
                return part.decode(errors="replace") if isinstance(part, bytes) else part or ""
            record.update({"status": "UNCERTAIN_TIMEOUT", "timed_out": True, "stdout": text(error.stdout), "stderr": text(error.stderr), "finished_at": now()})
            hashes = re.findall(r"Signing transaction: ([0-9a-f]{64})", record["stderr"])
            if hashes:
                record["transaction_hash"] = hashes[-1]
            self.journal["operations"][key] = record
            self.persist()
            raise RuntimeError("CLI timed out; public output retained for onchain reconciliation") from error
        record.update({"exit_code": result.returncode, "stdout": result.stdout.strip(), "stderr": result.stderr.strip(), "finished_at": now()})
        hashes = re.findall(r"Signing transaction: ([0-9a-f]{64})", result.stderr)
        if hashes:
            record["transaction_hash"] = hashes[-1]
            record["status"] = "AWAITING_CONFIRMATION"
            self.journal["operations"][key] = record
            self.persist()
            transaction = self.rpc("getTransaction", {"hash": hashes[-1]})
            record["transaction"] = {name: transaction[name] for name in ("status", "ledger", "createdAt", "applicationOrder") if name in transaction}
        if expect_error is not None:
            expected = f"Error(Contract, #{expect_error})"
            if result.returncode == 0 or expected not in result.stderr + result.stdout:
                record["status"] = "UNEXPECTED_RESULT"
            else:
                record["status"] = "EXPECTED_REJECTION"
            value = None
        elif result.returncode:
            record["status"] = "FAILED"
            value = None
        else:
            record["status"] = "SUCCESS"
            try:
                value = native(json.loads(result.stdout))
            except json.JSONDecodeError:
                value = result.stdout.strip()
            if response is not None:
                value = ops.decode_response(response, value)
            record["result"] = value
            if mutate and (not hashes or record["transaction"]["status"] != "SUCCESS"):
                record["status"] = "UNCONFIRMED"
        self.journal["operations"][key] = record
        self.persist()
        print(key, record["status"], record.get("transaction_hash", ""), flush=True)
        if record["status"] not in ("SUCCESS", "EXPECTED_REJECTION"):
            raise RuntimeError(f"{key}: {record['status']}: {result.stderr}")
        return value

    def simulate_uploads(self):
        paths = self.manifest["artifact_paths"]
        draft = ops.deployment_draft(self.manifest, *(paths[name] for name in ("core", "reserve", "loans")))
        report = {"network": "testnet", "broadcast": False, "observed_at": now(), "uploads": []}
        for step in draft["deployment_order"]:
            built = subprocess.run(step["upload_argv"], cwd=ROOT, capture_output=True, text=True, timeout=120)
            if built.returncode:
                raise RuntimeError(built.stderr)
            result = self.rpc("simulateTransaction", {"transaction": built.stdout.strip()})
            report["uploads"].append({"component": step["contract"], "wasm_sha256": step["wasm_sha256"], "simulation": {name: part for name, part in result.items() if name not in ("events", "stateChanges")}})
            save(ROOT / "config/testnet-rehearsal-simulations.json", report)
            if "error" in result:
                raise RuntimeError(result["error"])
            print("simulated", step["contract"], "resource fee", result["minResourceFee"], flush=True)

    def invoke(self, key, function, arguments, account=None, mutate=False, expect_error=None):
        account = account or self.by_kind["administrator_operator"]
        command = ops.invocation(self.manifest, account["public_address"], function, arguments, self.abi, simulate=True)
        if mutate:
            public = subprocess.check_output(["stellar", "keys", "address", account["alias"]], text=True).strip()
            if public != account["public_address"]:
                raise ValueError("local signer alias differs from reviewed public account")
            command[command.index("--source-account") + 1] = account["alias"]
            command[command.index("--send=no")] = "--send=yes"
        return self.command(key, command, mutate=mutate, response=function if expect_error is None else None, expect_error=expect_error)

    def deploy(self):
        network = self.rpc("getNetwork")
        assert network["passphrase"] == ops.TESTNET_PASSPHRASE
        m = self.manifest
        paths = m["artifact_paths"]
        draft = ops.deployment_draft(m, *(paths[name] for name in ("core", "reserve", "loans")))
        deployer = self.by_kind["administrator_operator"]
        assert deployer["public_address"] == m["deployer"]
        actual_deployer = subprocess.check_output(["stellar", "keys", "address", deployer["alias"]], text=True).strip()
        if actual_deployer != m["deployer"]:
            raise ValueError("local deployment signer differs from manifest deployer")
        for step in draft["deployment_order"]:
            for kind in ("upload", "create"):
                key = "deploy:" + step["contract"] + ":" + kind
                unsigned = step["upload_argv"] if kind == "upload" else step["argv"]
                command = [arg for arg in unsigned if arg != "--build-only"]
                command[command.index("--source-account") + 1] = deployer["alias"]
                expected = step["wasm_sha256"] if kind == "upload" else step["expected_id"]
                previous = self.recovered(key, command)
                if previous:
                    if previous["result"] != expected:
                        raise ValueError("stored deployment result differs from the reviewed manifest")
                    if not any(item["hash"] == previous["transaction_hash"] for item in m["deployment_transactions"]):
                        m["deployment_transactions"].append({"component": step["contract"], "action": kind, "hash": previous["transaction_hash"]})
                        save(MANIFEST, m)
                    continue
                built = subprocess.run(unsigned, cwd=ROOT, capture_output=True, text=True, timeout=120)
                if built.returncode:
                    raise RuntimeError(built.stderr)
                simulation = self.rpc("simulateTransaction", {"transaction": built.stdout.strip()})
                if "error" in simulation:
                    self.journal["observations"][key + ":simulation"] = simulation
                    self.persist()
                    raise RuntimeError(simulation["error"])
                self.journal["observations"][key + ":simulation"] = {name: value for name, value in simulation.items() if name not in ("events", "stateChanges")}
                self.persist()
                value = self.command(key, command, mutate=True)
                assert value == expected, (value, expected)
                m["deployment_transactions"].append({"component": step["contract"], "action": kind, "hash": self.journal["operations"][key]["transaction_hash"]})
                save(MANIFEST, m)
        m["release_status"] = "three isolated Testnet instances deployed; smoke checks in progress"
        save(MANIFEST, m)

    def view(self, function, arguments=None):
        return self.invoke("view:" + function + ":" + ops.digest(arguments or {})[:12], function, arguments or {})

    def reconcile(self):
        """Read current custody and wallets without repeating financial calls."""
        observations = self.journal["observations"]
        checks = observations.get("checks", {})
        if "completion" not in observations or not checks or not all(check["passed"] for check in checks.values()):
            raise RuntimeError("a completed, passing financial run is required")
        network = self.rpc("getNetwork")
        if network["passphrase"] != ops.TESTNET_PASSPHRASE:
            raise ValueError("unexpected network")
        expected = {2: 2_000_000, 3: 7_400_000, 4: 20_000_000, 5: 23_600_000, 6: 27_200_000}
        report = {"network": "testnet", "observed_at": now(), "broadcast": False, "execution_completed_at": self.journal["updated_at"], "accounts": []}
        for account in [self.by_kind["administrator_operator"], *self.members]:
            amount = self.balance(account["public_address"])
            required = expected[account["proposed_slot"]] if account["kind"] == "member" else 0
            if amount != required:
                raise RuntimeError("unexpected current USDC wallet balance: " + account["public_address"])
            report["accounts"].append({**account, "usdc_balance": format(decimal.Decimal(amount) / SCALE, ".7f"), "usdc_atomic_units": str(amount), "expected_atomic_units": str(required), "matches": True})

        def read(command):
            result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=60)
            if result.returncode:
                raise RuntimeError(result.stderr)
            return native(json.loads(result.stdout))

        m = self.manifest
        tokens = {}
        for label, address in (("core", m["contract_id"]), ("reserve", m["reserve_id"]), ("loans", m["loans_id"])):
            command = ["stellar", "contract", "invoke", "--id", m["asset_contract"], "--rpc-url", m["rpc_url"], "--network-passphrase", ops.TESTNET_PASSPHRASE, "--source-account", m["deployer"], "--send=no", "--", "balance", "--id", address]
            tokens[label] = int(read(command))
        if tokens != {"core": 0, "reserve": 1_119_800_000, "loans": 0}:
            raise RuntimeError("controlled token balances differ from the completed rehearsal")
        command = ops.invocation(m, m["deployer"], "custody", {}, self.abi, simulate=True)
        custody = ops.decode_response("custody", read(command))
        if custody != observations["custody_final"]:
            raise RuntimeError("current custody differs from the completed run")
        wallet_total = sum(int(account["usdc_atomic_units"]) for account in report["accounts"])
        total = wallet_total + sum(tokens.values())
        if total != 120 * SCALE:
            raise RuntimeError("the six 20-USDC grants do not reconcile")
        report.update({"core_token_balance_atomic_units": str(tokens["core"]), "reserve_token_balance_atomic_units": str(tokens["reserve"]), "loans_token_balance_atomic_units": str(tokens["loans"]), "wallet_total_atomic_units": str(wallet_total), "all_six_grants_total_atomic_units": str(total), "all_120_usdc_reconciled": True, "custody": custody, "confirmed_rehearsal_transactions": sum(operation.get("transaction", {}).get("status") == "SUCCESS" for operation in self.journal["operations"].values()), "regular_installments_confirmed": sum(key.startswith("payment:") and key.count(":") == 2 and operation.get("status") == "SUCCESS" for key, operation in self.journal["operations"].items()), "assertions_passed": len(checks), "expected_simulation_rejections": sum(operation.get("status") == "EXPECTED_REJECTION" for operation in self.journal["operations"].values()), "ledger": self.rpc("getLatestLedger")})
        for field in ("metadataXdr", "headerXdr"):
            report["ledger"].pop(field, None)
        save(ROOT / "config/testnet-rehearsal-final-balances.json", report)
        print(json.dumps(report, indent=2), flush=True)

    def check(self, label, condition):
        self.journal["observations"].setdefault("checks", {})[label] = {"passed": bool(condition), "observed_at": now()}
        self.persist()
        if not condition:
            raise AssertionError(label)

    def smoke(self):
        timestamp = int(self.rpc("getLatestLedger")["closeTime"])
        if timestamp >= 1_794_528_000:
            raise RuntimeError("the November 1 rehearsal exit boundary has arrived; review actual lifecycle state before continuing")
        m = self.manifest
        refund_started = self.journal["observations"].get("refund_check_started", False)
        self.check("reserve binding", self.view("reserve_address") == m["reserve_id"])
        self.check("loan manager binding", self.view("loan_manager_address") == m["loans_id"])
        roles = self.view("roles")
        self.check("role accounts", all(roles[role] == address for role, address in m["roles"].items()))
        self.check("native USDC binding", self.view("asset")["token"] == m["asset_contract"])
        code = ops.load_json(ROOT / "config/testnet-rehearsal-chain-code.json")
        expected_code = {m["contract_id"]: m["wasm_sha256"], m["reserve_id"]: m["reserve_wasm_sha256"], m["loans_id"]: m["loans_wasm_sha256"]}
        self.check("deployed code matches isolated manifest", {part["contract_id"]: part["wasm_sha256"] for part in code["components"]} == expected_code)
        if "custody_before_smoke" not in self.journal["observations"]:
            self.journal["observations"]["custody_before_smoke"] = self.view("custody")
            self.persist()
        main = self.identity("create_circle", "main")
        request = {"duration_months": 6, "payout_amount": "180000000", "cohort": {"year": 2026, "month": 11, "day": 1}}
        self.invoke("circle:main", "create_circle", {"id": main, "request": request}, mutate=True)
        self.journal["observations"]["main_circle_id"] = main
        self.persist()
        self.invoke("pool:topup20", "top_up", {"id": self.identity("top_up", "20usdc"), "amount": "200000000"}, mutate=True)
        assessor = self.by_kind["assessor"]
        claims = self.journal["observations"].setdefault("assessment_requests", {})
        expected_totals = {2: 198_000_000, 3: 192_600_000, 4: 180_000_000, 5: 176_400_000, 6: 172_800_000}
        for member in self.members:
            slot = member["proposed_slot"]
            address = member["public_address"]
            if address not in claims:
                claims[address] = {"member": address, "version": 1, "monthly_capacity": "100000000", "status": "Eligible", "evidence": "Bank", "policy_version": 1, "audit_reference": None, "issued_at": timestamp, "expires_at": timestamp + 90 * 86_400}
                self.persist()
            self.invoke(f"assessment:{slot}", "submit_assessment", {"request": claims[address]}, account=assessor, mutate=True)
            enrollment = self.identity("join", "main-slot-" + str(slot))
            self.invoke(f"join:{slot}", "join", {"id": enrollment, "request": {"circle_id": main, "member": address, "slot": slot, "accept_binding": False}}, account=member, mutate=True)
            for period in range(1, 7):
                arguments = {"id": self.identity("pay_installment", f"main-slot-{slot}-period-{period}"), "enrollment_id": enrollment, "period": period, "amount": str(expected_totals[slot] // 6)}
                receipt = self.invoke(f"payment:{slot}:{period}", "pay_installment", arguments, account=member, mutate=True)
                self.check(f"payment amount slot {slot} period {period}", int(receipt["amount"]) == expected_totals[slot] // 6)
                fee = {2: 3_000_000, 3: 2_100_000, 4: 0, 5: 0, 6: 0}[slot]
                self.check(f"payment components slot {slot} period {period}", int(receipt["service_fee"]) == fee and int(receipt["principal"]) == expected_totals[slot] // 6 - fee and receipt["refundable"] is True)
                if period == 1:
                    check_name = f"exact payment retry slot {slot}"
                    if check_name not in self.journal["observations"].get("checks", {}):
                        before = self.balance(address)
                        retry = self.invoke(f"payment-retry:{slot}:1", "pay_installment", arguments, account=member, mutate=True)
                        self.check(check_name, retry == receipt and self.balance(address) == before)
            record = self.view("enrollment", {"id": enrollment})
            self.check(f"full schedule paid slot {slot}", int(record["actual_member_paid"]) == expected_totals[slot] and int(record["refundable_paid"]) == expected_totals[slot] and not record["completed"])
            if not refund_started or slot != 2:
                self.check(f"wallet remainder slot {slot}", self.balance(address) == 20 * SCALE - expected_totals[slot])
        custody = self.journal["observations"]["custody_after_prepayment"] if refund_started else self.view("custody")
        expected_cash = {"controlled_cash": 1_119_800_000, "pool_cash": 200_000_000, "refund_reserved_cash": 919_800_000, "payout_cash": 0, "reward_reserved_cash": 0, "advance_receivable": 0, "unpaid_fee_receivable": 0, "fees_collected": 0, "rewards_funded": 0}
        self.check("pre-cutoff custody buckets", all(int(custody["accounting"][key]) == value for key, value in expected_cash.items()))
        self.check("pre-cutoff full cash backing", int(custody["actual_token_balance"]) == 1_119_800_000 and int(custody["unallocated_cash"]) == 0 and int(custody["backing_shortfall"]) == 0)
        self.journal["observations"]["custody_after_prepayment"] = custody
        member = self.members[0]
        main_enrollment = self.identity("join", "main-slot-2")
        first_payment = {"id": self.identity("pay_installment", "main-slot-2-period-1"), "enrollment_id": main_enrollment, "period": 1, "amount": "33000001"}
        self.invoke("guard:conflicting-payment-id", "pay_installment", first_payment, account=member, expect_error=100)
        self.invoke("guard:early-activation", "activate_circle", {"circle_id": main}, expect_error=55)
        self.invoke("guard:early-completion", "complete_enrollment", {"id": main_enrollment}, account=member, expect_error=55)
        disposable = self.identity("create_circle", "refund-only-exit-check")
        exit_id = self.identity("join", "refund-exit-slot-2")
        if not refund_started:
            self.journal["observations"]["profile_before_refund_check"] = self.view("member_profile", {"member": member["public_address"]})
            self.journal["observations"]["refund_check_started"] = True
            self.persist()
        self.invoke("circle:refund-check", "create_circle", {"id": disposable, "request": request}, mutate=True)
        self.invoke("join:refund-check", "join", {"id": exit_id, "request": {"circle_id": disposable, "member": member["public_address"], "slot": 2, "accept_binding": False}}, account=member, mutate=True)
        payment = self.invoke("payment:refund-check", "pay_installment", {"id": self.identity("pay_installment", "refund-check-tenth"), "enrollment_id": exit_id, "period": 1, "amount": "1000000"}, account=member, mutate=True)
        self.check("partial proportional allocation", int(payment["principal"]) == 909_090 and int(payment["service_fee"]) == 90_910)
        self.invoke("exit:refund-check", "exit_enrollment", {"id": exit_id}, account=member, mutate=True)
        profile = self.view("member_profile", {"member": member["public_address"]})
        previous_profile = self.journal["observations"]["profile_before_refund_check"]
        self.check("exit releases only disposable capacity", profile["months"] == previous_profile["months"] and profile["unpaid_deadlines"] == previous_profile["unpaid_deadlines"])
        refund = self.invoke("refund:claim", "claim_enrollment_refund", {"id": exit_id}, account=member, mutate=True)
        self.check("whole protected refund", int(refund["amount"]) == 1_000_000 and self.balance(member["public_address"]) == 2_000_000)
        retry = self.invoke("refund:retry", "claim_enrollment_refund", {"id": exit_id}, account=member, mutate=True)
        self.check("refund retry has no second transfer", retry == refund and self.balance(member["public_address"]) == 2_000_000)
        after = self.view("custody")
        self.check("refund restores original custody", after == custody)
        roster = self.view("circle_enrollment", {"circle_id": main})
        self.check("five real members", set(roster["slots"]) == {"2", "3", "4", "5", "6"} and not roster["cancelled"])
        self.check("main escrow total", int(roster["member_paid_cash"]) == 919_800_000 and int(roster["escrow_cash"]) == 919_800_000)
        self.check("fees and discounts remain unreleased", int(roster["fees_collected"]) == 0 and not roster["pending_rewards"])
        ended = self.view("enrollment", {"id": exit_id})
        self.check("exited refund fully settled", ops.enum_case(ended["status"]) == "Exited" and int(ended["refundable_paid"]) == 0 and int(ended["refund_due"]) == 0 and int(ended["refund_paid"]) == 1_000_000)
        ended_roster = self.view("circle_enrollment", {"circle_id": disposable})
        self.check("disposable roster has no cash liability", not ended_roster["slots"] and int(ended_roster["escrow_cash"]) == 0 and int(ended_roster["refund_due"]) == 0 and int(ended_roster["refunds_paid"]) == 1_000_000)
        self.journal["observations"].update({"custody_final": after, "main_roster": roster, "disposable_circle_id": disposable, "disposable_enrollment_id": exit_id, "disposable_enrollment": ended, "disposable_roster": ended_roster, "main_circle": self.view("circle", {"id": main}), "completion": "Immediate live funding/enrollment/prepayment/retry/refund checks complete; activation and payouts await original real dates."})
        self.persist()
        print(self.journal["observations"]["completion"], flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=("simulate", "deploy", "smoke", "inspect", "reconcile"))
    parser.add_argument("--execute", action="store_true", help="execute the specifically authorized Testnet rehearsal transactions")
    args = parser.parse_args()
    if args.phase in ("deploy", "smoke") and not args.execute:
        parser.error("deploy/smoke require explicit --execute")
    run = Rehearsal()
    if args.phase == "simulate":
        run.simulate_uploads()
    elif args.phase == "deploy":
        run.deploy()
    elif args.phase == "inspect":
        for function in ("asset", "roles", "reserve_address", "loan_manager_address", "custody", "circle_count"):
            print(function, json.dumps(run.view(function)), flush=True)
    elif args.phase == "reconcile":
        run.reconcile()
    else:
        run.smoke()


if __name__ == "__main__":
    main()
