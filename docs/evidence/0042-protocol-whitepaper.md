# 0042: Protocol whitepaper sources and document production

Date: 2026-11-10 (Africa/Nairobi).

User request: Create a comprehensive protocol whitepaper called **Onchain
RoSCA/VSLAs** in `docs`, researching online references and local documentation,
using the Uniswap v4 whitepaper's format.

## Deliverables

- [Editable Markdown paper](../ONCHAIN_ROSCA_VSLAS_WHITEPAPER.md).
- [11-page PDF reading edition](../ONCHAIN_ROSCA_VSLAS_WHITEPAPER.pdf).
- [Standalone HTML reading edition](../ONCHAIN_ROSCA_VSLAS_WHITEPAPER.html).
- [Rendering instructions](../whitepaper/README.md),
  [renderer](../whitepaper/render_whitepaper.py),
  [print style](../whitepaper/print.css),
  [pagination helper](../whitepaper/paginate.js), and
  [architecture figure](../whitepaper/architecture.svg).
- [Documentation decision](../decisions/0044-protocol-whitepaper.md), updated
  [project status](../status.md), and decision/evidence indexes.

## Research and content review

Read the governing protocol plan and current status, relevant decisions,
operations notes, recent execution evidence, contract manifests and accounting
definitions. Consulted the linked Uniswap v4 PDF for its academic structure.
Researched primary academic RoSCA references, CARE's December-2025-revised VSLA
manual published in January 2026, CARE/VSL Associates methodology, official
Circle USDC material, and official Stellar asset/storage/authorization sources.
Context7 was used to resolve `/stellar/rs-soroban-sdk` and query authorization
and persistent-storage documentation. Current research did not change reviewed
dependency versions. External references and their access date are listed in
the paper; abstract-only research is disclosed where full text was unavailable.

A separate read-only review compared the draft's financial and implementation
claims with the specification and evidence. Corrections clarified that the
59 Testnet transactions include six deployment transactions; slot 1 remains
vacant until activation; reserve/loan artifact bytes can be reused while release
inventories and deployed identities differ; default refund credit excludes
previous charge payments; replacement does not grant completion credit; and
capacity alone is insufficient for enrollment. These are documentation
clarifications, not financial-rule changes.

## Document production and inspection

Generated both reading editions with:

```sh
python3 docs/whitepaper/render_whitepaper.py
```

The existing Python `markdown_it` package and cached Chromium were used.
Chromium needed a narrowly scoped sandbox escalation for local socket behavior;
rendering then succeeded. No software was installed. Local CSS, pagination code,
and SVG are embedded in HTML; no remote presentation asset was requested.

Browser inspection recorded eleven pages, zero overflowing columns, zero marked
oversized blocks, zero headings stranded at a column end, and one architecture
figure with one caption. It confirmed exact preservation of the source-rendered
non-whitespace text, excluding deliberately repeated table headers. Independent
PDF page-dictionary inspection also counted eleven pages. Visual previews
covered the title/abstract, equations, architecture table/figure, references,
and appendices. These are document-production checks, not contract verification.

Repository-relative Markdown links and reference-number consistency were
inspected separately: all 86 local reference targets across the paper and its
new supporting Markdown records exist, and all 22 numbered references match
body citations. The final Markdown has 7,310 whitespace-separated words; the
PDF has a valid PDF signature, eleven page dictionaries, and 383,438 bytes.
`git diff --check` passed. A further visual review inspected the title page,
architecture page, and final references/appendices page. Online citations support
background/platform claims; repository decisions/evidence support protocol and
implementation claims.

## Scope and limitations

No contract tests were added or run, no release WASM was rebuilt, no transaction
was simulated or submitted, and no network or financial state was changed.
Prior execution results quoted in the whitepaper remain tied to their original
linked records and artifacts. There is no new independent security audit or
claim of Mainnet readiness.

The paper is a dated technical description subordinate to the protocol plan.
The PDF and HTML embed their presentation assets but do not bundle the linked
repository documents or external publications. Those relative references need
the matching repository checkout. The 11-page layout reflects the supplied
fonts and renderer; another browser/font environment may paginate differently.

## Files changed

- `docs/ONCHAIN_ROSCA_VSLAS_WHITEPAPER.md`
- `docs/ONCHAIN_ROSCA_VSLAS_WHITEPAPER.html`
- `docs/ONCHAIN_ROSCA_VSLAS_WHITEPAPER.pdf`
- `docs/whitepaper/README.md`
- `docs/whitepaper/render_whitepaper.py`
- `docs/whitepaper/print.css`
- `docs/whitepaper/paginate.js`
- `docs/whitepaper/architecture.svg`
- `docs/status.md`
- `docs/decisions/0044-protocol-whitepaper.md`
- `docs/decisions/README.md`
- `docs/evidence/0042-protocol-whitepaper.md`
- `docs/evidence/README.md`
