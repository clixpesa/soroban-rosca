# 0034: Phase 16 public Testnet preparation

Date: 2026-11-07 (Africa/Nairobi)
Status: prepared, not deployed

The user explicitly requested generated role addresses. Native CLI identity
generation completed without funding or secret output. The private identity
store is outside the repository; no private key/seed was read into this session.
The public inventory is [testnet-roles.json](../../config/testnet-roles.json).

| Purpose | Public address |
|---|---|
| Administrator/operator/deployer | `GDSRV5GOWIQ37TTS7YGQKYOECKY6N5UIXEEDL3VXHN2QKUXJ7QODBKEX` |
| Assessor | `GCQR4VMO47GSHWXBENYUSFDXCE4EZDTO2BQFTTUXRQULMF7EIBOXGOSY` |
| Guardian | `GBWBODGX574FO4JRERAL5EATBHQ5WCKYKOHLMHG3CAS3FEOZ4MSU5JRF` |
| Expected core | `CA76NUWLBU627OBUSJPEEACVC5TGHDOEKLYWID5O7FRRNP4D7YXDYPOK` |
| Expected reserve | `CDPZKJRKCJJ7XQ7SN5GDQF2IYAB724ZAG5TG5KQZNKHNBF6HNF2EGS6S` |

These are generated keys and expected contract IDs. No account activation,
code upload or deployment is claimed.

## Reviewable preparation

- [Release manifest](../../config/testnet-release.json): Phase 15 source commit,
  exact core/reserve hashes, public salts, expected IDs, three roles, reviewed
  Testnet asset and five sidecar hashes. Both expected IDs independently match
  `stellar contract id wasm --network testnet --source-account ... --salt ...`.
- [Deployment draft](../../config/testnet-deployment-draft.json): exact unsigned
  upload/create argv for reserve followed by core. All use public sources,
  `--build-only` and `--optimize=false`. These were generated, **not executed**.
  Build-only creates do not upload code and do not simulate; each upload/create
  needs sequential external preflight, assembly, signing and confirmation.
- [Funding draft](../../config/testnet-funding-draft.json): exact public account
  targets and RPC-advertised Friendbot request URLs; none was requested. Operator
  USDC trustline/faucet preparation remains external. No reserve top-up amount
  or actual deposit is implied.
- [Nine launch drafts](../../config/testnet-launch-draft.json): all nine exact
  requests for December 1, 2026, with stable IDs. All validated against the
  interface exported from the exact core WASM. No `create_circle` was invoked.
- [Scenario matrix](0034-phase-16-scenarios.md): expected behavior, local coverage
  and live observations separately marked.

Validation actually performed: public StrKey checks and three-role separation,
both offline contract-ID derivations, both file hashes, sidecar hashes, deployment
constructor arguments and nine seed inputs. Phase 15 records the 31 operations
cases. No signing or transaction submission occurred during these checks.

The explicit manifest RPC was read using:

```sh
stellar network info --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase 'Test SDF Network ; September 2015' \
  --output json-formatted
```

It returned the exact Testnet passphrase, protocol 30, RPC version
`30.0.0-13e53516633c3ce1281c7edbacb607107d3a4e55` and Friendbot
`https://friendbot.stellar.org/`. This read did not fund an account. An initial Python
urllib request received HTTP 403. A descriptive `rosca-ops/1.0` user agent and
JSON Accept header resolved the request; the actual tool then successfully read
`getNetwork`, returning protocol 30, the reviewed passphrase and Friendbot URL.
All 31 operations tests still pass. This is network metadata evidence, not live
contract event ingestion. Known network resource limits were separately read
and recorded in [Phase 15 resources](0033-phase-15-resources.json).

## Next live gate

Review and explicitly authorize the concrete funding/deployment actions under
[AGENTS.md](../../AGENTS.md). Keep signing outside the editor. Before submitting,
reverify Circle's issuer/SAC metadata, current protocol compatibility, unsigned
resource/auth preflight and deployer funding. After each transaction, retain its
hash and actual ledger result, then verify code hashes, reserve binding and core
asset/roles/custody. Circle seeding and each financial scenario require their
reviewed transactions; the draft files do not authorize them.

No deployment, signature, trustline, Testnet USDC transfer or public smoke/soak
scenario has been observed. The December calendar cannot be accelerated in the
production contract. Local deterministic-time coverage is not live elapsed-time
evidence. No Mainnet configuration or write access was enabled.

Sources: [account/Friendbot guidance](https://developers.stellar.org/docs/build/guides/transactions/create-account),
[Stellar Lab funding](https://lab.stellar.org/account/fund),
[Circle faucet](https://faucet.circle.com/),
[pinned deploy command](https://github.com/stellar/stellar-cli/blob/v28.1.0/cmd/soroban-cli/src/commands/contract/deploy/wasm.rs).

## Files changed for Phase 16 preparation

- `config/testnet-roles.json`
- `config/testnet-release.json`
- `config/testnet-deployment-draft.json`
- `config/testnet-funding-draft.json`
- `config/testnet-launch-draft.json`
- `scripts/ops/rosca_ops.py` (descriptive read-only RPC request headers)
- `config/README.md`
- `docs/OPERATIONS.md`
- `docs/status.md`
- `docs/decisions/0036-phase-16-testnet-preparation.md`
- `docs/decisions/README.md`
- `docs/evidence/0034-phase-16-testnet-preparation.md`
- `docs/evidence/0034-phase-16-scenarios.md`
- `docs/evidence/README.md`
