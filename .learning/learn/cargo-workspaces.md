# Cargo workspaces

## Virtual workspace

A workspace manifest with **no `[package]` section** is *virtual*: it owns members and nothing else.

```toml
[workspace]
members = ["core", "ui"]
resolver = "3"
```

Consequences:

- one `Cargo.lock` at the root, shared by all members
- one `target/` directory at the root
- `cargo run` at the root **fails** — no root package to run. Use `cargo run -p ui`
- `cargo build` / `cargo test` / `cargo clippy` work across all members

## Members are manifests, not folders

Cargo reads every member's `Cargo.toml` **before compiling anything**, to build the package graph (deps, features, targets).

So deleting `core/Cargo.toml` while `"core"` is listed gives:

```
error: failed to load manifest for workspace member `.../core`
```

and nothing compiles — not even the healthy crates. This is manifest resolution, not a code error. A workspace is a declared set of crates, not a directory scan.

## Resolver

The resolver decides how features unify across the graph.

- edition 2021 → resolver 2
- edition 2024 → resolver 3 (MSRV-aware resolution)

A virtual workspace has no edition of its own, so state it explicitly. Mismatch is a silent source of "works in one crate, not the other".

## Per-crate `.gitignore` is a trap

A `ui/.gitignore` containing `/target` does nothing in a workspace: the build output is at the root `target/`. Keep one `.gitignore` at the root with `/target`, and delete the per-crate copies.
