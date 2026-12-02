# rust-analyzer and proc macros

## How proc macros reach the editor

A proc-macro crate compiles to a **`.so`** (a dynamic library). rust-analyzer expands `rsx!`, `asset!`, `#[component]` by *loading that `.so`* and calling into it.

The `.so` and the expander must agree on an internal **metadata version**. rustc raises it between releases.

Symptom when they disagree:

```
Cannot create expander for .../libdioxus_core_macro-*.so:
unsupported metadata version 11
```

Note what goes wrong: only files that use proc macros show errors. Everything else looks fine. `cargo` and `clippy` are clean, because they use the real rustc.

## Diagnosis rule

> If cargo builds and the editor disagrees, believe cargo.
> If the editor mentions `proc macro`, `metadata version`, or "failed to load", it's the editor's toolchain — never your code.

## Fix

The rustup component is built from the same source as its toolchain, so versions cannot drift:

```sh
rustup component add rust-analyzer
```

Then point the editor at the rustup binary (VS Code/Cursor):

```json
"rust-analyzer.server.path": "/home/<user>/.cargo/bin/rust-analyzer"
```

Zed bundles its own and offers no override: update Zed. Neovim takes whatever is on `PATH`, so it's fixed by the component install alone.

## Gotchas

- `~/.cargo/bin/rust-analyzer` can exist as a **rustup shim with the component missing** — invoking it errors `Unknown binary 'rust-analyzer' in official toolchain`, and the editor silently falls back to its bundled copy.
- After `rustup update`, restart the server. Old `.so` artifacts + new rustc, or new `.so` + old expander, both break.
- Stale artifacts: `cargo clean -p <crate>` then restart.
