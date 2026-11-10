# 0044: Add a source-linked protocol whitepaper

Date / status: 2026-11-10 (Africa/Nairobi) / documentation complete.

Context and user requirement: Create a comprehensive whitepaper in `docs`,
titled **Onchain RoSCA/VSLAs**, using online references and this repository's
documentation, with the presentation of the Uniswap v4 whitepaper as a guide.

Verified sources / environment: The current protocol plan, decisions, status,
operations guide, accounting and contract manifests; previously recorded
local/Testnet evidence; primary RoSCA research, CARE's current VSLA manual,
VSL Associates methodology, official Stellar/Circle documentation, and the
[Uniswap v4 paper](https://app.uniswap.org/whitepaper-v4.pdf). Current SDK
documentation was researched with Context7; reviewed dependency pins remain
unchanged. See the whitepaper's numbered references for direct sources.

Decision: Keep Markdown as the editable paper source, with derived standalone
HTML and an 11-page two-column PDF. Include a local SVG architecture figure,
equations, exact pricing tables, worked examples, implementation status, risks,
and source links. Preserve a small local rendering workflow under
`docs/whitepaper/` using available Markdown parsing and Chromium, without
installing dependencies or loading remote presentation assets.

Reason and tradeoff: Markdown remains reviewable alongside the specification,
while PDF provides a shareable reading edition in the requested academic style.
Generated editions must be regenerated after source changes. Repository-relative
references require the accompanying checkout; external sources remain linked.

Effect on acceptance, privacy, custody or evidence: No financial rule, custody
path, role power, release configuration, contract source, dependency, or deployed
state changes. The paper explicitly distinguishes the implemented rotating model
from traditional VSLA share purchases/share-out and social funds. It separates
prior local evidence from live Testnet achievements, pending lifecycle dates,
and remaining release gaps. No raw assessment records or signing material are
included, and no affiliation with the format reference is claimed.

Unresolved gate / follow-up: Update the dated status claims when actual project
evidence changes, then regenerate both reading editions. The paper does not
resolve existing Mainnet, live archival/restoration, default-entitlement
restoration, or independent-review gates.

Supersedes: None. The protocol plan remains the governing product specification.
