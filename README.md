# Planned Purchases NY

A free site showing which New York hospitals and care facilities have filed plans to add or replace medical equipment. A daily Rust job sorts public state filings into one file, and Cloudflare serves it as a static site.

This project is independent and not affiliated with New York State.

Status: the daily refresh is built; the first publish has not happened yet. How it works: [docs/learn/daily-refresh.md](docs/learn/daily-refresh.md).

## Layout

| Folder | Holds |
| --- | --- |
| `crates/core` | Record types, stages and the rules of the published file. No network or file access. |
| `crates/source-ny` | New York filings. |
| `crates/pipeline` | The daily job: fetch, sort, check, write. |
| `contract` | JSON Schema for `projects.json`. |
| `config/equipment` | One file per equipment type. |
| `fixtures` | Made-up sample data and labeled filings for tests. |
| `web` | The page. |
| `docs` | Notes on the design and on the Rust used. |

## Checks

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

```sh
cd web
npm ci
npm run typecheck && npm run lint && npm test && npm run build
```
