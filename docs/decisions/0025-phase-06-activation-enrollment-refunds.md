# 0025: Phase 06 activation and protected enrollment refunds

Date / status: 2026-11-07 (Africa/Nairobi) / source implementation; runtime verification pending.

## Context and user requirement

The user requested the next implementation phase. The status calls for bounded
implementation of the lifecycle policy already confirmed in decisions 0020–0024.
This step implements eligible cutoff finalization, active-member escrow release,
pool-owned vacancy schedules, and protected enrollment exit/cancellation refunds.
It does not introduce a new product-rule choice or new discretionary authority.

## Verified sources / versions / environment

- Read the protocol plan, repository instructions, current status, and existing
  enrollment, payment, reserve, and arithmetic implementations before editing.
- Retain `soroban-sdk = 28.0.0` and all workspace dependency pins. No OpenZeppelin
  dependency is newly linked; these transitions use the existing SDK primitives.
- Queried Context7's official Stellar SDK repository for token calls and storage
  TTL patterns. Its rolling documentation is not a version pin. Checked the
  installed SDK 28 source for `TokenClient`, `MuxedAddress`, persistent storage,
  and client argument conversions. See [SDK 28 token source](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/token.rs)
  and [storage source](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/storage.rs).
- Read [Stellar authorization documentation](https://developers.stellar.org/docs/learn/fundamentals/contract-development/authorization).
  Direct invoker-contract authorization permits the contract's own bound token
  transfer; member authorization separately gates the refund claim.

## Decision

1. Only the current combined administrator/operator finalizes activation,
   including authenticated retries. Require cutoff inclusive and at most two
   actual vacancies; count actual members before constructing pool positions.
   Keep actual-member and pool-position records separate. Activation never
   rechecks an existing member's assessment/capacity or rewrites their schedule.
2. Release all live members' pre-cutoff receipts atomically, bounded by twelve
   members and twelve receipts each. Preserve historical receipts and actual
   payment totals; set current refundable escrow to zero only for those active
   enrollments. Remaining circle escrow must exactly equal outstanding ended
   enrollments' refund liabilities. The persistent activation identity prevents
   repeat release and duplicate events.
3. Separate member cash from promised pool subsidies. Release/post `base - reward`
   as member-funded payout principal and the embedded fee as collected pool cash.
   Keep unfunded discounts in `pending_rewards`, keyed by original period. No
   reserve buffer or subsidy liquidity is needed now. A discounted $28.80 payment
   therefore posts $28.80 payout cash and a $1.20 pending requirement, not $30 of
   funded cash. This changes funding timing without changing anyone's economics.
   Existing post-cutoff on-time collection remains available before activation.
4. Pool vacancies snapshot full base funding in every original period and the
   slot's single original payout entitlement. No fictional self-paid fee, reward,
   borrower debt, or refund is created. These are schedules, not evidence of
   actual cash funding/recovery. Actual pool funding/recovery waits for group
   funding and payout implementation.
5. An ended enrollment's member claims the entire protected refund to their
   stored address in the bound USDC token. The caller supplies only enrollment
   identity. Include all actual pre-cutoff member cash, including fees; exclude
   pool amounts. Preserve historical payment totals/receipts and cumulative
   refunds paid. A persistent receipt handles exact retries and zero amounts.
   Slot reuse never changes the historical refund owner. No guardian pause,
   assessment freshness, current-slot, or default-group gate blocks this claim.
6. Positive refunds require the exact reserved-refund ledger transition, fully
   backed recorded cash, and exact contract-decrease/member-increase checks.
   All other buckets and unallocated tokens remain unchanged. The transaction
   atomically records ledger, enrollment, circle, receipt, and event.
7. Persist activation/refund records and expose bounded TTL maintenance. New
   enrollment/roster fields change storage encoding; use a fresh deployment.
   No storage migration or live upgrade is implemented or authorized.

## Reason and tradeoff

The existing full-subsidy release method requires pool liquidity and cannot
serve no-buffer activation. New member-only arithmetic methods defer actual
subsidy funding without weakening the cash equality. Per-period requirements
retain attribution for later aggregate groups; future prepaid principal must
also remain committed to its original obligations. None of these bookkeeping
changes authorizes payout of an incompletely funded group.

Circle cash now reconciles as:

```text
escrow_cash + payout_cash + fees_collected + refunds_paid
    = member_paid_cash + rewards_funded
```

Global controlled cash still equals the funded cash buckets only. Pending
discounts and pool vacancy schedules are noncash requirements, not extra assets.

## Effect on acceptance, privacy, custody or evidence

Adds the first outgoing contract path, confined to already-backed enrollment
refunds. No arbitrary recipient, amount, token, withdrawal, payout, treasury,
keeper, or upgrade authority is introduced. No sensitive documents or keys are
collected. No tests/builds or transactions were requested or performed.

## Unresolved gate / follow-up

Compilation and runtime/resource verification remain pending user request.
Partial/inclusive/late collection, deadline-group snapshots and commitments,
vacancy funding/recovery, coverage, payouts, default refunds/groups, penalties,
cures, and loans remain subsequent bounded implementation work. Broader caller
permissions and outgoing emergency controls remain unavailable.

Supersedes: Phase 05's implementation-only absence of activation/refund transfers
and eager subsidy posting on new post-cutoff receipts. Confirmed financial
amounts and product-policy decisions are unchanged.
