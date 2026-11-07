# RoSCA on Stellar

A Rust/Soroban workspace for rotating savings and credit circles using Circle's
native USDC on Stellar. The [protocol plan](docs/ROSCA_PROTOCOL_PLAN.md) defines
financial behavior; [AGENTS.md](AGENTS.md) defines development rules.

Phases 07–15 implement cumulative partial payments, arrears/cure, complete deadline
funding groups, payouts, scheduled defaults, loans and default refund groups.
The user-authorized fresh deployment uses a compact core, an immutable reserve and a separate core-authorized loan manager.
All three WASMs fit the observed Testnet code-size limit. Local
native and release-WASM evidence is recorded in [status](docs/status.md) and the
[latest local evidence](docs/evidence/0035-loan-manager-contract.md). Public Testnet
simulation/deployment and longer live observations remain pending. Mainnet is
not enabled.

```text
contracts/rosca/         Financial lifecycle policy, roles, schedules and records
contracts/reserve/       Core-bound USDC custody and reconciled cash ledger
contracts/loans/         Core-bound loan state, interest and repayment allocation
contracts/hello-world/   Preserved starter example
config/                 Build pins, asset allowlist, public ABI and inventories
scripts/build.sh        Version-checked, locked Stellar WASM build
scripts/verify-release.sh  Repeatable local release checks
scripts/ops/            Unsigned operations planner and durable journal
```

The core constructor is `(operator, assessor, guardian, usdc, reserve, loans)`. The
operator also holds administrator authority; the three role accounts remain
distinct. Assessor/guardian replacement and acceptance-based administrator
handover retain that arrangement. The guardian can pause and resume enrollment;
existing obligations and permitted payment/refund paths remain available.

The loan manager stores debt and interest, applies principal-first/oldest-due
allocation, and retains exact repayment receipts. The core remains responsible
for original circle obligations and actual reserve transfers; a failed token
transfer rolls back all three contracts.

The reserve constructor is `(core, usdc)`. Its immutable binding authorizes only
the core to receive, reclassify or send recorded funds. It holds all controlled
USDC, keeping free pool cash, payouts, rewards and protected refunds separate.
Derive all three addresses before deployment. Deploy the reserve and loan manager
against the future core address, then deploy the core.
There is no upgrade, migration, direct administrator withdrawal or arbitrary
recipient path. The core and reserve enforce the reviewed Testnet USDC identity. The loan
manager constructor takes only its immutable core binding; it holds no assets.

Use integer atomic units: 10,000,000 units per USDC. Circle schedules, discounts,
fees, contribution principal, advances, charges and refunds remain separate.
Every payout and default refund waits for its entire funding group. Delayed
processing retains original financial dates. Bank/mobile-money review stays
offchain; assessment records contain minimal authorized claims only.

The compact public ABI exposes named financial mutations plus `read` and
`maintain` dispatchers. Use the typed Rust `RoscaContractClient` or the friendly
aliases in [configuration](config/README.md). Positional response schemas, event
schemas and numeric error codes are versioned sidecars and belong with all three
hashed WASMs. Pure schedule/calendar quotes remain reusable Rust helpers. They
are not exported contract entry points. Earlier storage/client formats require a
fresh deployment.

Build with the reviewed local tool versions:

```sh
bash scripts/build.sh
```

The wrapper checks [toolchain pins](config/toolchain.env) and invokes
`stellar contract build --locked`. SDK 28.0.0 and reviewed dependency versions
remain pinned in Cargo files; do not substitute a direct WASM Cargo build.
Artifacts land in `target/wasm32v1-none/release/`.

The explicit verification workflow is:

```sh
bash scripts/verify-release.sh
```

It builds, checks ABI sidecars, runs operations/native cases, then exercises the
same release core/reserve/loan-manager WASMs. Fixtures preserve the Testnet binding and use a
token double at its reviewed SAC identity. They do not establish real Circle
SAC behavior, signatures, current-network resource pricing or archival recovery.
Full controlled-time cases cover 6/10/12 months and both cohorts, including leap
February. There is no production clock override or authorization bypass.

Follow the [operations runbook](docs/OPERATIONS.md) to prepare public manifests,
unsigned deployment sequences, nine-circle seed requests, bounded lifecycle work,
read-only event ingestion and reconciliation. The tool never executes commands,
signs or broadcasts. Public role addresses are not funded accounts or deployed
contracts. Signing stays in the external operator environment after authorization
for the concrete transaction.

Formal-default payout restoration remains unavailable. Full cure through exact
day 90 prevents conversion; settled benefits cannot be duplicated. Live
protocol-30 compatibility, real signatures/SAC interactions, archival/restoration
and long-running public Testnet observations remain release evidence gaps.
See the [roadmap](docs/IMPLEMENTATION_ROADMAP.md),
[decisions](docs/decisions/README.md), and [evidence](docs/evidence/README.md).
