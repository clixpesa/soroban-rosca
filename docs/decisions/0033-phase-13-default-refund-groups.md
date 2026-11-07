# 0033: Phase 13 default refund funding groups

Date: 2026-11-07 (Africa/Nairobi)

Status: source implementation of confirmed rules; fresh-deployment schema.

Normal and standalone refund snapshots catch up the complete onchain circle registry before freezing the matured default registry. Discovery, route selection and assignment use bounded cursors, stable claim identities and fixed day-90 amounts. Existing assignments cannot be moved out of an older blocked group. A standalone snapshot proves no available normal route before committing claims, adds no payout date or 48-hour delay, and settles only after all claims are funded. Normal payouts and refunds share a full-funding gate. The funding_status view reports combined requirements and explicitly marks incomplete refund discovery. A future restoration seam remains internal and inactive; no discretionary cancellation or post-benefit restoration is exposed.

Financial policy and role powers are unchanged. No upgrade or live migration is supplied.
