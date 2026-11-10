# Whitepaper presentation assets

The editable publication source is
[`../ONCHAIN_ROSCA_VSLAS_WHITEPAPER.md`](../ONCHAIN_ROSCA_VSLAS_WHITEPAPER.md).
Its sibling HTML and PDF files are derived publication artifacts. Edit the
Markdown or the assets here, then regenerate both artifacts together:

```sh
python3 docs/whitepaper/render_whitepaper.py
```

The helper uses the Python `markdown_it` package and a local Chromium browser.
It finds Chromium on `PATH` or in an existing Playwright browser cache. A custom
browser path can be passed with `--browser /path/to/chrome`. Use `--html-only`
to generate just the standalone HTML. It does not install software, fetch remote
fonts or figures, or run any contract build, test, simulation or transaction.

`print.css` supplies the serif, two-column academic presentation;
`paginate.js` flows the document into explicit US Letter pages, repeats headers
when tables span columns, and numbers pages. `architecture.svg` is the
repository-native protocol figure. The renderer embeds these assets into the
HTML so the HTML and PDF can be shared without a separate asset directory.

The whitepaper remains subordinate to the project's
[protocol plan](../ROSCA_PROTOCOL_PLAN.md); it does not replace or change the
governing specification. The HTML/PDF embed presentation assets, not the linked
source documents. Online references remain usable when a paper is shared on its
own. Repository-relative links require the accompanying checkout or an
equivalent hosted documentation tree.

The presentation takes its structure from the
[Uniswap v4 whitepaper](https://app.uniswap.org/whitepaper-v4.pdf). No Uniswap
logo, author identity, affiliation or protocol claim is inherited.
