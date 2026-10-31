# Configuration

`toolchain.env` pins the actual Rust compiler, Cargo, and Stellar CLI versions
checked by `bash scripts/build.sh`. This works with the installed Rust toolchain's
`stable` name while requiring its compiler and Cargo to report exactly 1.99.1.
It does not install tools or update dependencies. Rustup channel names alone are
not version pins. Cargo.toml pins direct SDK/OpenZeppelin versions; Cargo.lock
records resolved dependencies. Keep Cargo.lock under version control.

`networks/testnet.toml` and `networks/mainnet.toml` are separate, incomplete
deployment inventories. They are not loaded by the contract or build script and
provide no transaction authorization controls. Before deployment, verify Circle's
USDC issuer for that network, derive and verify its Stellar Asset Contract,
review the RPC and passphrase, and supply role addresses through a reviewed
deployment process. Empty values are intentional; neither file is deployable.

Never add signing keys, RPC credentials, personal assessment data, or private
identity configurations here. There are no deployment/signing scripts in Phase 01.
