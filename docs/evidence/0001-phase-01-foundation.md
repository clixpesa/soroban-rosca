# 0001: Phase 01 implementation and build evidence

Date: 2026-10-31 (Africa/Nairobi)

Scope: initial workspace foundation and read-only confirmed circle terms. This
record reports compilation and source inspection, not financial acceptance,
simulation, security audit, or deployment evidence.

## Inputs and environment

Read AGENTS.md, docs/ROSCA_PROTOCOL_PLAN.md, docs/status.md,
docs/evidence/README.md, and docs/decisions/README.md. The misspelled requested
evidence path was resolved to the existing directory. The initial workspace had
a Hello World starter, SDK/OpenZeppelin pins, a lockfile, and empty status.

| Item | Observed value |
| --- | --- |
| rustc | 1.99.1 (58cf8f9c3 2026-10-13) |
| Cargo | 1.99.1 (5f94df478 2026-08-27) |
| Rust toolchain name | stable-x86_64-unknown-linux-gnu |
| Installed targets | wasm32v1-none; x86_64-unknown-linux-gnu |
| Stellar CLI | 28.1.0 (c0f4d0da891bbf214c08b8c5035ae6db80e9a3bd) |
| Direct Soroban SDK | =28.0.0, retained |
| Declared OpenZeppelin packages | stellar-access, stellar-tokens, stellar-macros =0.8.0, retained and unused |

## Primary-source research

Context7 resolved `/stellar/rs-soroban-sdk` and supplied the official SDK's macro
documentation for `contract`, `contractimpl`, `contracttype`, and `contracterror`.
The pinned SDK compiled the resulting struct/error ABI in the actual WASM build.

- [SDK macro reference](https://github.com/stellar/rs-soroban-sdk/blob/main/_autodocs/api-reference/macros.md)
- [SDK v28.0.0 manifest](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/Cargo.toml):
  Rust minimum 1.91.0, which the selected compiler satisfies.
- [OpenZeppelin v0.8.0 manifest](https://github.com/OpenZeppelin/stellar-contracts/blob/v0.8.0/Cargo.toml):
  SDK 28.0.0 and OpenZeppelin package 0.8.0 compatibility at the manifest level.
- [Stellar CLI v28.1.0 release](https://github.com/stellar/stellar-cli/releases/tag/v28.1.0):
  installed CLI commit prefix matches the release.
- [Stellar environment setup](https://developers.stellar.org/docs/build/smart-contracts/getting-started/setup)
  and [CLI installation](https://developers.stellar.org/docs/tools/cli/install-cli):
  official toolchain and WASM target guidance.

`stellar contract build --help` was also read locally to confirm the installed
CLI's `--locked` behavior. No dependency versions were upgraded.

## Implemented behavior

- `terms` rejects durations outside 6/10/12 months, slots outside 1..duration,
  and payouts outside $180..$24,000 or off the $60 grid.
- Amounts use i128 at seven-decimal precision. Rates use signed basis points
  copied from plan section 2.2. Base principal, fees, discounts, and member pay-in
  are separate full-circle totals. A discount reduces pay-in; it is not a second
  reward transfer.
- Valid payouts are multiples of 600,000,000 atomic units. Multiplication by the
  integer basis-point rate followed by division by 10,000 is exact for all valid
  inputs. Bounded amounts and fixed rates keep these operations within i128.
- `launch_templates` returns $180, $240, and $300 for each duration. Templates
  have no circle IDs, dates, members, or stored state.
- The enrollment policy is documented in decision 0002 and the plan. Enrollment
  enforcement and completion tracking are not yet implemented.

These are implementation descriptions from source inspection. No functional
test cases or fixture replay were added or executed.

## Commands and observed results

| Command | Result |
| --- | --- |
| `git status --short` | Failed: exposed metadata is not recognized as a Git repository. No commit/diff claim is made. |
| `rustc --version`, `cargo --version`, `stellar --version` | Succeeded; versions recorded above. |
| `rustup toolchain list`, `rustup target list --installed`, `rustup component list --installed` | Succeeded; required WASM target and rustfmt are installed. |
| `cargo fmt --package rosca` | Succeeded; formatted the new crate. |
| `cargo metadata --offline --format-version 1` | Failed because uncached `android_system_properties v0.1.6` would require HTTP. This broad metadata command does not establish dependency-cache completeness. It added the local crate to Cargo.lock before failing. |
| `diff -u` against the saved pre-change lockfile | The only lockfile change is the new rosca 0.1.0 package depending on soroban-sdk. No resolved dependency version changed. |
| `cargo fmt --package rosca -- --check` | Passed. |
| `bash -n scripts/build.sh` | Passed shell syntax check. |
| `bash scripts/build.sh` | Passed version guards and the locked Stellar build for both workspace contracts. |
| `sha256sum target/wasm32v1-none/release/rosca.wasm` | Matched the CLI-reported hash below. |

## WASM outputs

| Artifact | Optimized size | SHA-256 |
| --- | ---: | --- |
| target/wasm32v1-none/release/rosca.wasm | 4,824 bytes | cbf462d6127175b2d499bfd22c68d055d004cfa6a784eda665aaf9f680708c32 |
| target/wasm32v1-none/release/hello_world.wasm | 633 bytes | d7ca95042e364820bbfc260b1ece7eab37ee0d18f15eee84d7eeadef1e76afe2 |

The CLI reported RoSCA exports `terms` and `launch_templates`. Build output is
ignored by `.gitignore`. No tests, simulations, signatures, broadcasts, or
deployments were performed. No secrets or member documents were used.

## Files changed in this session

New files:

- [contracts/rosca/Cargo.toml](../../contracts/rosca/Cargo.toml)
- [contracts/rosca/src/lib.rs](../../contracts/rosca/src/lib.rs)
- [contracts/rosca/src/rules.rs](../../contracts/rosca/src/rules.rs)
- [contracts/rosca/src/error.rs](../../contracts/rosca/src/error.rs)
- [scripts/build.sh](../../scripts/build.sh)
- [config/toolchain.env](../../config/toolchain.env)
- [config/README.md](../../config/README.md)
- [config/networks/testnet.toml](../../config/networks/testnet.toml)
- [config/networks/mainnet.toml](../../config/networks/mainnet.toml)
- [docs/decisions/0001-phase-01-foundation.md](../decisions/0001-phase-01-foundation.md)
- [docs/decisions/0002-slot-1-experience.md](../decisions/0002-slot-1-experience.md)
- [docs/evidence/0001-phase-01-foundation.md](0001-phase-01-foundation.md)

Updated files:

- [README.md](../../README.md)
- [.gitignore](../../.gitignore)
- [Cargo.lock](../../Cargo.lock)
- [docs/ROSCA_PROTOCOL_PLAN.md](../ROSCA_PROTOCOL_PLAN.md): enrollment wording
  aligned with the user's confirmed choice, including invariant 5. Section 2.5
  already contained the two-circle threshold when the amendment was applied;
  that wording was preserved.
- [docs/status.md](../status.md)
- [docs/decisions/README.md](../decisions/README.md)
- [docs/evidence/README.md](README.md)
