"""Operational invariants; no network access, accounts, signing, or broadcasting."""

import copy
import datetime as dt
import hashlib
import json
import tempfile
import unittest
from pathlib import Path

import rosca_ops as ops


def fixture():
    return {"schema_version": 1, "network": "testnet", "network_passphrase": ops.TESTNET_PASSPHRASE,
            "rpc_url": "https://soroban-testnet.stellar.org", "asset_issuer": ops.USDC_ISSUER,
            "asset_contract": ops.usdc_sac(), "wasm_sha256": "a" * 64,
            "contract_id": ops.encode_address(bytes([9]) * 32), "deployer": ops.encode_address(bytes([7]) * 32, 48),
            "roles": {name: ops.encode_address(bytes([index]) * 32, 48) for index, name in enumerate(
                ("administrator_operator", "assessor", "guardian"), 1)}}


ABI = {"top_up": ["id", "amount"], "create_circle": ["id", "request"],
       "activate_circle": ["circle_id"], "cancel_underfilled": ["circle_id", "by"],
       "discover_group": ["deadline", "limit"], "fund_group_circle": ["deadline", "index"],
       "execute_payout": ["circle_id", "period"], "process_arrears": ["id"], "process_default": ["enrollment_id"]}


def action(manifest, key="reserve-1"):
    return {"kind": "reserve_top_up", "key": key, "function": "top_up", "arguments": {"id": "b" * 64, "amount": "17"},
            "source": manifest["roles"]["administrator_operator"], "due_at": 100, "economic_at": 90}


class ConfigurationTests(unittest.TestCase):
    def test_from_address_derivation_matches_pinned_cli(self):
        self.assertEqual(ops.contract_id("GDSRV5GOWIQ37TTS7YGQKYOECKY6N5UIXEEDL3VXHN2QKUXJ7QODBKEX", "01" * 32),
                         "CCQP2USUZSIU2PQSFLUDYBNWJ4NBWZWWQTK2KUIRTQDSOWRVZVFY6BBX")

    def test_compact_alias_encodes_tagged_scvals_and_void_padding(self):
        manifest = fixture()
        argv = ops.invocation(manifest, manifest["deployer"], "obligation", {"enrollment_id": "b" * 64, "period": 2}, {"read": ["request"]})
        self.assertEqual(argv[-3], "read")
        request = json.loads(argv[-1])
        self.assertEqual(request, [{"u32": ops.compact_aliases()["obligation"]["selector"]}, {"bytes": "b" * 64}, {"u32": 2}])
        argv = ops.invocation(manifest, manifest["deployer"], "roles", {}, {"read": ["request"]})
        self.assertEqual(json.loads(argv[-1])[1:], ["void", "void"])
        self.assertEqual(ops.typed_scval({"Normal": [123]}, "RefundBatchKey"), {"vec": [{"symbol": "Normal"}, {"u64": "123"}]})

    def test_packed_record_decoder_preserves_atomic_values_and_nested_records(self):
        schemas = {"Inner": [{"name": "amount", "type": "i128"}], "Outer": [
            {"name": "items", "type": "Map<u32, Vec<Inner>>"}, {"name": "optional", "type": "Option<Inner>"}]}
        self.assertEqual(ops.decode_record("Outer", [{"1": [["123456789"]]}, None], schemas),
                         {"items": {"1": [{"amount": "123456789"}]}, "optional": None})
        with self.assertRaises(ValueError):
            ops.decode_record("Outer", [], schemas)

    def test_deployment_triple_is_immutable_bound_and_hash_checked(self):
        manifest = fixture()
        manifest.update(schema_version=3, core_salt="01" * 32, reserve_salt="02" * 32, loans_salt="03" * 32)
        for prefix in ("core", "reserve", "loans"):
            manifest["contract_id" if prefix == "core" else prefix + "_id"] = ops.contract_id(manifest["deployer"], manifest[prefix + "_salt"])
        with tempfile.TemporaryDirectory() as directory:
            core, reserve, loans = [Path(directory) / (name + ".wasm") for name in ("core", "reserve", "loans")]
            for path, hash_key in ((core, "wasm_sha256"), (reserve, "reserve_wasm_sha256"), (loans, "loans_wasm_sha256")):
                path.write_bytes(("reviewed " + path.stem).encode())
                manifest[hash_key] = hashlib.sha256(path.read_bytes()).hexdigest()
            draft = ops.deployment_draft(manifest, str(core), str(reserve), str(loans))
            commands = draft["deployment_order"]
            self.assertEqual([item["contract"] for item in commands], ["reserve", "loans", "core"])
            for item in commands[:2]:
                self.assertIn(manifest["contract_id"], item["argv"])
            self.assertEqual(commands[2]["argv"][-2:], ["--loans", manifest["loans_id"]])
            self.assertEqual(commands[1]["expected_id"], manifest["loans_id"])
            for item in commands:
                self.assertIn("--build-only", item["argv"])
                self.assertIn("--build-only", item["upload_argv"])
                self.assertIn("--optimize=false", item["upload_argv"])
                self.assertEqual(item["upload_argv"][2], "upload")
            loans.write_bytes(b"changed")
            with self.assertRaises(ValueError):
                ops.deployment_draft(manifest, str(core), str(reserve), str(loans))
            manifest["schema_version"] = 2
            with self.assertRaises(ValueError):
                ops.deployment_draft(manifest, str(core), str(reserve), str(loans))
        manifest["schema_version"] = 3
        manifest["loans_id"] = manifest["reserve_id"]
        with self.assertRaises(ValueError):
            ops.validate_manifest(manifest)

    def test_sac_derivation_matches_pinned_cli_output(self):
        # Independently observed using stellar-cli 28.1.0 contract id asset.
        self.assertEqual(ops.usdc_sac(), "CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA")

    def test_reject_secret_source_alias_and_bad_checksum(self):
        manifest = fixture()
        with self.assertRaises(ValueError):
            ops.invocation(manifest, "alice", "top_up", {"id": "b" * 64, "amount": "17"}, ABI)
        with self.assertRaises(ValueError):
            ops.public_address(manifest["roles"]["assessor"][:-1] + "X", "account")

    def test_role_separation_and_network_binding(self):
        manifest = fixture()
        manifest["roles"]["guardian"] = manifest["roles"]["assessor"]
        with self.assertRaises(ValueError):
            ops.validate_manifest(manifest)
        manifest = fixture()
        manifest["network"] = "mainnet"
        with self.assertRaises(ValueError):
            ops.validate_manifest(manifest)

    def test_no_credential_bearing_rpc_url(self):
        for url in ("http://example.com", "https://key:secret@example.com", "https://example.com?key=secret"):
            with self.assertRaises(ValueError):
                ops.network_url(url)

    def test_abi_argv_are_unsigned_and_exact(self):
        manifest = fixture()
        args = {"id": "b" * 64, "amount": "17"}
        argv = ops.invocation(manifest, manifest["deployer"], "top_up", args, ABI)
        self.assertIn("--build-only", argv)
        self.assertNotIn("--send=yes", argv)
        self.assertEqual(argv[-4:], ["--id", "b" * 64, "--amount", "17"])
        self.assertIn("--send=no", ops.invocation(manifest, manifest["deployer"], "top_up", args, ABI, True))
        with self.assertRaises(ValueError):
            ops.invocation(manifest, manifest["deployer"], "top_up", {"amount": "17"}, ABI)

    def test_read_rpc_allowlist_rejects_writes_before_io(self):
        with self.assertRaises(ValueError):
            ops.rpc("https://example.com", "sendTransaction", {})

    def test_abi_parser_reads_real_cli_entry_shape(self):
        self.assertEqual(ops.abi_functions([{"function_v0": {"name": "top_up", "inputs": [{"name": "id"}, {"name": "amount"}]}}]),
                         {"top_up": ["id", "amount"]})


class CalendarTests(unittest.TestCase):
    def test_february_leap_and_nominal_months(self):
        for year, expected_day in ((2027, 27), (2028, 28)):
            calendar = ops.circle_calendar(dt.date(year, 2, 1), 6)
            february, march = calendar["rounds"][:2]
            self.assertEqual(dt.datetime.fromtimestamp(february["contribution_deadline"], dt.timezone.utc).day, expected_day)
            self.assertEqual(february["nominal_month"], 2)
            self.assertEqual(february["payout_at"], ops.unix(dt.date(year, 3, 1)))
            self.assertEqual(march["payout_at"], ops.unix(dt.date(year, 3, 30)))

    def test_fifteenth_opening_and_cutoff(self):
        calendar = ops.circle_calendar(dt.date(2026, 11, 15), 10)
        self.assertEqual(calendar["opens_at"], ops.unix(dt.date(2026, 10, 15)))
        self.assertEqual(calendar["join_cutoff"], ops.unix(dt.date(2026, 12, 1)))
        self.assertEqual(calendar["rounds"][0]["payout_at"], ops.unix(dt.date(2026, 12, 15)))

    def test_successor_skips_closed_cutoff_with_equality(self):
        self.assertEqual(ops.successor(dt.date(2026, 11, 1), ops.unix(dt.date(2026, 12, 1))), dt.date(2026, 12, 1))

    def test_nine_seed_requests_keep_economics_and_ids(self):
        manifest = fixture()
        first = ops.seed_actions(manifest, dt.date(2027, 1, 1), "launch")
        self.assertEqual(first, ops.seed_actions(manifest, dt.date(2027, 1, 1), "launch"))
        self.assertEqual(len({item["arguments"]["id"] for item in first}), 9)
        self.assertEqual({item["arguments"]["request"]["payout_amount"] for item in first}, {"1800000000", "2400000000", "3000000000"})


class JournalTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.path = Path(self.directory.name) / "ops.sqlite"
        self.manifest = fixture()
        self.journal = ops.Journal(self.path, self.manifest)

    def tearDown(self):
        self.journal.close()
        self.directory.cleanup()

    def test_exact_retry_survives_restart_and_conflict_is_rejected(self):
        request = action(self.manifest)
        identity = self.journal.enqueue(request, ABI)
        self.journal.close()
        self.journal = ops.Journal(self.path, self.manifest)
        self.assertEqual(self.journal.enqueue(request, ABI), identity)
        request["arguments"]["amount"] = "18"
        with self.assertRaises(ValueError):
            self.journal.enqueue(request, ABI)
        self.assertEqual(len(self.journal.due(100)), 1)
        self.assertEqual(self.journal.due(100)[0]["payload"]["arguments"]["amount"], "17")

    def test_downtime_and_backoff_retain_economic_dates(self):
        identity = self.journal.enqueue(action(self.manifest), ABI)
        self.assertEqual(self.journal.due(99), [])
        self.journal.attempt(identity, 1000, "simulation_failed")
        self.assertEqual(self.journal.due(1014), [])
        record = self.journal.due(1015)[0]
        self.assertEqual((record["due_at"], record["economic_at"], record["attempts"]), (100, 90, 1))

    def test_successful_partial_funding_keeps_job_pending_until_views_clear_it(self):
        request = action(self.manifest)
        request["kind"] = "group_funding"
        identity = self.journal.enqueue(request, ABI)
        self.journal.observe(identity, "c" * 64, "succeeded")
        self.assertEqual(len(self.journal.due(1000)), 1)
        self.journal.retire_from_views([{"kind": request["kind"], "key": request["key"]}])
        self.assertEqual(self.journal.due(1000), [])

    def test_external_success_is_labeled_and_cannot_be_reversed(self):
        identity = self.journal.enqueue(action(self.manifest), ABI)
        self.journal.observe(identity, "c" * 64, "succeeded")
        self.journal.observe(identity, "c" * 64, "succeeded")
        self.assertEqual(self.journal.due(1000), [])
        state = self.journal.db.execute("SELECT state FROM jobs WHERE id=?", (identity,)).fetchone()[0]
        self.assertEqual(state, "operator_observed_success")
        with self.assertRaises(ValueError):
            self.journal.observe(identity, "d" * 64, "failed")

    def test_journal_cannot_be_reused_after_deployment_change(self):
        changed = copy.deepcopy(self.manifest)
        changed["contract_id"] = ops.encode_address(bytes([8]) * 32)
        with self.assertRaises(ValueError):
            ops.Journal(self.path, changed)

    def page(self, ledger=100):
        return {"latestLedger": ledger + 10, "oldestLedger": 1, "cursor": "opaque-next", "events": [
            {"id": "event-1", "ledger": ledger, "contractId": self.manifest["contract_id"], "inSuccessfulContractCall": True,
             "txHash": "c" * 64, "topic": [], "value": {}}]}

    def test_manager_events_are_included_and_foreign_contracts_excluded(self):
        manifest = fixture()
        manifest.update(schema_version=3, core_salt="01" * 32, reserve_salt="02" * 32, loans_salt="03" * 32,
                        reserve_wasm_sha256="b" * 64, loans_wasm_sha256="c" * 64)
        for prefix in ("core", "reserve", "loans"):
            manifest["contract_id" if prefix == "core" else prefix + "_id"] = ops.contract_id(manifest["deployer"], manifest[prefix + "_salt"])
        journal = ops.Journal(Path(self.directory.name) / "triple.sqlite", manifest)
        try:
            page = self.page()
            page["events"][0]["contractId"] = manifest["loans_id"]
            foreign = copy.deepcopy(page["events"][0])
            foreign.update(id="foreign-1", contractId=self.manifest["contract_id"])
            page["events"].append(foreign)
            self.assertEqual(journal.ingest_page(page, 90)["events_inserted"], 1)
            changed = copy.deepcopy(manifest)
            changed["loans_wasm_sha256"] = "d" * 64
            with self.assertRaises(ValueError):
                ops.Journal(Path(self.directory.name) / "triple.sqlite", changed)
        finally:
            journal.close()

    def test_event_page_deduplicates_and_resumes_opaque_cursor(self):
        first = self.journal.ingest_page(self.page(), 90)
        self.assertEqual(first["events_inserted"], 1)
        self.assertEqual(self.journal.ingest_page(self.page(), None)["events_inserted"], 0)
        self.assertEqual(self.journal.meta("event_cursor"), "opaque-next")

    def test_event_gap_and_reset_fail_without_losing_history(self):
        self.journal.ingest_page(self.page(), 90)
        reset = self.page()
        reset["latestLedger"] = 50
        with self.assertRaises(ValueError):
            self.journal.ingest_page(reset, None)
        gap = self.page()
        gap["oldestLedger"] = 101
        with self.assertRaises(ValueError):
            self.journal.ingest_page(gap, None)
        self.assertEqual(self.journal.db.execute("SELECT COUNT(*) FROM events").fetchone()[0], 1)

    def test_conflicting_event_identity_rolls_back_page(self):
        self.journal.ingest_page(self.page(), 90)
        conflict = self.page()
        conflict["events"][0]["value"] = {"different": True}
        with self.assertRaises(ValueError):
            self.journal.ingest_page(conflict, None)
        self.assertEqual(self.journal.meta("event_latest_ledger"), "110")


class PlannerTests(unittest.TestCase):
    def snapshot(self):
        manifest = fixture()
        calendar = ops.circle_calendar(dt.date(2026, 11, 1), 6)
        circle_id = "a" * 64
        return manifest, {"network": "testnet", "contract_id": manifest["contract_id"], "roles": manifest["roles"],
                          "ledger_timestamp": calendar["rounds"][0]["contribution_deadline"] + 1, "ledger": 100,
                          "circles": [{"circle": {"id": circle_id, "calendar": calendar, "slots": [0] * 6},
                                       "roster": {"cancelled": False, "slots": {str(i): {} for i in range(4)}},
                                       "activation": {"activated_at": calendar["join_cutoff"]},
                                       "enrollments": []}], "groups": []}

    def test_underfilled_cutoff_cannot_plan_activation(self):
        manifest, snapshot = self.snapshot()
        snapshot["circles"][0]["activation"] = None
        snapshot["circles"][0]["roster"]["slots"].pop("0")
        plan = ops.plan_actions(manifest, snapshot, ABI)
        cutoff = [item for item in plan["actions"] if item["kind"] == "cutoff"]
        self.assertEqual([item["function"] for item in cutoff], ["cancel_underfilled"])

    def test_pre_cutoff_snapshot_cannot_choose_final_membership(self):
        manifest, snapshot = self.snapshot()
        snapshot["circles"][0]["activation"] = None
        snapshot["ledger_timestamp"] = snapshot["circles"][0]["circle"]["calendar"]["join_cutoff"] - 1
        plan = ops.plan_actions(manifest, snapshot, ABI)
        self.assertEqual(plan["actions"], [])
        self.assertEqual(plan["refresh_at"], [snapshot["ledger_timestamp"] + 1])

    def test_cancelled_view_retires_only_its_local_circle_jobs(self):
        manifest, snapshot = self.snapshot()
        snapshot["circles"][0]["roster"]["cancelled"] = True
        plan = ops.plan_actions(manifest, snapshot, ABI)
        self.assertEqual(len(plan["retire"]), 7)
        self.assertEqual({item["kind"] for item in plan["retire"]}, {"cutoff", "payout"})
        self.assertEqual(plan["actions"], [])

    def test_discovery_cursor_and_original_payout_time_survive_delay(self):
        manifest, snapshot = self.snapshot()
        first = snapshot["circles"][0]["circle"]["calendar"]["rounds"][0]
        snapshot["groups"] = [{"deadline": first["contribution_deadline"], "cursor": 4, "complete": False}]
        plan = ops.plan_actions(manifest, snapshot, ABI)
        discovery = next(item for item in plan["actions"] if item["key"] == str(first["contribution_deadline"]) + ":4")
        self.assertEqual(discovery["due_at"], first["contribution_deadline"] + 1)
        payout = next(item for item in plan["actions"] if item["kind"] == "payout")
        self.assertEqual(payout["due_at"], first["payout_at"])

    def test_role_rotation_requires_manifest_refresh(self):
        manifest, snapshot = self.snapshot()
        snapshot["roles"] = copy.deepcopy(snapshot["roles"])
        snapshot["roles"]["administrator_operator"] = manifest["deployer"]
        with self.assertRaises(ValueError):
            ops.plan_actions(manifest, snapshot, ABI)

    def test_loan_catchup_uses_period_cursor_and_original_clock(self):
        manifest, snapshot = self.snapshot()
        start = snapshot["ledger_timestamp"] - 91 * ops.SECONDS_PER_DAY
        record = {"id": "b" * 64, "status": "Enrolled"}
        snapshot["circles"][0]["enrollments"] = [{"record": record, "loan": {"default_at": start, "periods": 1}}]
        abi = ABI | {"process_arrears": ["enrollment_id"], "process_loan": ["enrollment_id", "limit"]}
        jobs = ops.plan_actions(manifest, snapshot, abi)["actions"]
        loan = next(job for job in jobs if job["kind"] == "loan_accrual")
        self.assertEqual(loan["arguments"]["limit"], 24)
        self.assertEqual(loan["economic_at"], start + 30 * ops.SECONDS_PER_DAY)

    def test_refund_builder_resumes_fixed_snapshot_cursor(self):
        manifest, snapshot = self.snapshot()
        key = {"Standalone": ["c" * 64]}
        snapshot["refund_batches"] = [{"key": key, "stage": "Plan", "snapshot_at": 100,
                                       "catch_up_cursor": 1, "default_cursor": 3, "candidate_cursor": 2}]
        abi = ABI | {"discover_refund_only": ["id", "limit"]}
        first = ops.plan_actions(manifest, snapshot, abi)
        job = next(job for job in first["actions"] if job["kind"] == "refund_discovery")
        self.assertEqual(job["arguments"], {"id": "c" * 64, "limit": 4})
        self.assertEqual(job["economic_at"], 100)
        snapshot["refund_batches"][0]["candidate_cursor"] = 3
        second = ops.plan_actions(manifest, snapshot, abi)
        next_job = next(job for job in second["actions"] if job["kind"] == "refund_discovery")
        self.assertNotEqual(job["key"], next_job["key"])

    def test_reconciliation_excludes_noncash_and_unallocated_from_reserve(self):
        result = ops.reconcile({"custody": {"accounting": {"controlled_cash": "100", "payout_cash": "20", "pool_cash": "30",
                                   "reward_reserved_cash": "10", "refund_reserved_cash": "40", "advance_receivable": "1000"},
                                   "actual_token_balance": "150"}, "groups": [{"deadline": 7, "shortfall": "12"}]})
        self.assertEqual(result["cash_buckets"]["pool_cash"], "30")
        self.assertEqual(result["unallocated_cash"], 50)
        self.assertEqual(result["alerts"][0]["atomic_amount"], 12)
        self.assertFalse(result["financial_complete"])


if __name__ == "__main__":
    unittest.main()
