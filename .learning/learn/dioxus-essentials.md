# Dioxus 0.7 essentials

## Platform = cargo feature

```toml
[features]
default = ["desktop"]
web = ["dioxus/web"]
desktop = ["dioxus/desktop"]
mobile = ["dioxus/mobile"]
```

`dx serve --desktop` compiles with `--no-default-features --features desktop`. The CLI reads these features to decide what to build, which is why the table must stay accurate.

`default = ["desktop"]` means plain `dx serve` targets desktop. An untouched template defaults to `web`.

## Entry point

`fn main` is two lines: `dioxus::launch(App)`. `launch` dispatches to the renderer's launch. Components return `Element` and are written with `rsx!`.

## Assets

`asset!("/assets/x.css")` (manganis) records the path at **compile time**; `dx` copies, hashes and bundles it. Assets are not loaded by runtime-relative path.

Deleting an asset means deleting its `asset!` const too, or the build fails.

## Signals

`Signal<T>` is `Copy` — cheap to pass into closures, backed by a generational arena.

Never hold a read or write guard across an `.await`: the borrow stays live and other writes fail while it's pending. `ui/clippy.toml` encodes this as `await-holding-invalid-types` (`GenerationalRef`, `GenerationalRefMut`, `WriteLock`).

## `dx check` version warning

```
dx and dioxus versions are incompatible!
  dx version: 0.7.11
  dioxus versions: [0.7.10]
```

Benign: 0.7.11 was a CLI-only patch release, so the crates stayed at 0.7.10. There is no 0.7.11 crate to upgrade to. The check continues and reports `No issues found`.

## Files `dx new` adds

- `Dioxus.toml` — app/asset/web config
- `clippy.toml` — the signal-across-await lint, genuinely useful
- `README.md` — template docs, delete
- `AGENTS.md` — only if the "LLM prompts" option is accepted; it **shadows the root `AGENTS.md`** for everything under `ui/`
