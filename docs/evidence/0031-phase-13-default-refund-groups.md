# 0031: Phase 13 default refund funding groups

Date: 2026-11-07 (Africa/Nairobi)

Normal and standalone refund snapshots catch up the complete onchain circle registry before freezing the matured default registry. Discovery, route selection and assignment use bounded cursors, stable claim identities and fixed day-90 amounts. Existing assignments cannot be moved out of an older blocked group. A standalone snapshot proves no available normal route before committing claims, adds no payout date or 48-hour delay, and settles only after all claims are funded. Normal payouts and refunds share a full-funding gate. The funding_status view reports combined requirements and explicitly marks incomplete refund discovery. A future restoration seam remains internal and inactive; no discretionary cancellation or post-benefit restoration is exposed.

Validation actually performed: `cargo test -p rosca --locked`: 37 passed, 0 failed; formatting and whitespace checks passed. Cases cover unmaterialized defaults, deterministic routing, existing blocked assignments, protected original-period cash, partial funding, full standalone snapshots, normal payout equality and exact settlement retries. The official CLI WASM build succeeded, but the initial 191,802-byte artifact exceeded the observed 131,072-byte Testnet code-size limit. A size optimization/release-readiness correction remains Phase 15 work. Public Testnet currently reports protocol 30; pinned CLI 28.1.0 warned that its settings decoding may be incomplete. No dependency upgrade was made.

No live signing, deployment or transaction was performed. Native transfer cases use a fixture token double, not live Circle SAC evidence.
