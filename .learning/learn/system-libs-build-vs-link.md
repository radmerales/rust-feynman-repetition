# System libraries: build scripts vs the linker

Rust crates that wrap C libraries (`foo-sys`) fail in two distinct places, with very different error quality.

## Stage 1 — build script (readable)

A `build.rs` runs `pkg-config` to find headers and libs:

```
Package javascriptcoregtk-4.1 was not found in the pkg-config search path
```

The crate ships a `.pc` lookup, and `pkg-config` was told to look for it. This error names the package you need.

## Stage 2 — linker (opaque)

If the build script finds its metadata but the actual `.so` is absent, or a *different* crate asks for a lib with no probe, you get:

```
rust-lld: error: unable to find library -lxdo
```

`-lNAME` = "link `libNAME.so`". No version, no package name, no hint.

**Heuristic:** a failure at the very last step of a build, with a bare `-l<name>`, is always a missing system library.

## `-dev` vs runtime packages

On Debian/Ubuntu:

| Package | Ships |
|---|---|
| `libxdo3` | `libxdo.so.3` (runtime only) |
| `libxdo-dev` | `libxdo.so` symlink, headers, `libxdo.pc` |

Compiling needs the `-dev` package. Installing the runtime one changes nothing.

Check without building:

```sh
pkg-config --exists libxdo && echo ok || echo missing
```

## Practical habit

When a GUI/graphics/media crate fails, install the `-dev` set *before* re-running the build, and confirm with `pkg-config --exists` per library rather than guessing from the error text.
