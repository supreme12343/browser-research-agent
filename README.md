# 16-browser-research-agent

Original, std-only, offline research **planner**. **It does no actual browsing and fetches nothing** — it plans research for you to execute in a real browser. No crates, no network, no API keys.

It decomposes a question into sub-questions, generates search queries, scores supplied sources (`"Title | URL"`) with a heuristic rubric (domain authority, https, recency/evidence cues, clickbait penalties), and prints a synthesis outline.

## Run

```sh
cargo run   # demo question + sample sources
cargo run -- "Are heat pumps effective in cold climates?" \
  "Official study 2025 | https://www.energy.gov/heat-pumps" \
  "Shocking secret!!! | http://blog.example/x"
cargo test
```

Example output:

```
[ 83/100 A (trust, still cross-check)] Official study 2025
[ 15/100 D (weak: find better)] Shocking secret!!!
Reminder: nothing was fetched or verified; grades are planning aids only.
```

## License

AGPL-3.0-only. See [../LICENSE](../LICENSE).

## UI

Agent Console (Raylight design, same for all 20 tools): `cargo run --bin ui -- 7878`, then open http://127.0.0.1:7878 — see [UI.md](UI.md).
