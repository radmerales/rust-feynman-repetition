# Lockfiles and MSRV

## What a lockfile is

`Cargo.lock` records the **exact** version of every crate in the graph, transitively. `Cargo.toml` says "some 2.x"; the lock says "2.0.2".

- Application / binary → **commit it**. Reproducible builds beat floating versions.
- Library → usually don't (consumers resolve their own).

## `cargo install` ignores lockfiles by default

`cargo install foo` re-resolves the graph fresh, taking the newest semver-compatible version of every dependency — including ones `foo`'s authors never tested together.

`--locked` uses the `Cargo.lock` **shipped inside the published crate**, i.e. the author's tested graph.

Real case: `dioxus-cli 0.7.11` resolves `kstring 2.0.5`, which requires rustc 1.96. The shipped lockfile pins `kstring 2.0.2` and builds on 1.93.

**Rule:** if a binary install fails on an MSRV error, try `--locked` before touching your toolchain.

## MSRV

`rust-version` in a manifest is a *declaration*, not an enforcement. A transitive dep can raise its MSRV in a patch release and break you with no change on your side. The lockfile is the thing that keeps you where you were.

## Related trap: prebuilt binaries and glibc

A prebuilt release binary is linked against the build machine's glibc, and glibc is forward-compatible only:

- built on glibc 2.39 → runs on 2.39+
- your 2.35 → `version 'GLIBC_2.39' not found`

Check with `ldd --version`. Nothing "fixes" this locally; you compile from source or upgrade the distro.
