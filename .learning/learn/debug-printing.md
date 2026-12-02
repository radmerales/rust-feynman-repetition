# Print-based debugging: `dbg!`, `Debug`, and when to stop

## `dbg!`

```
dbg!(expression)
```

Writes to **stderr**:

```
[src/graph.rs:42:9] expression = value
```

- file, line, column of the call
- the expression's **source text**
- the value, via `Debug`

**It returns its argument**, so it's transparent to surrounding code: usable mid-chain, in `let`, and with multiple args (`dbg!(a, b)` prints both; `dbg!()` prints only the location).

Self-labelling is the point — no more `println!("nodes = {:?}", nodes)` that lies once you move it.

## Three gotchas

1. **Needs `Debug`, not `Display`.** Same requirement as `assert_eq!`.
2. **Swallowed by the test harness.** `cargo test` captures stdout *and* stderr, showing them only on failure. Use `cargo test -- --nocapture`.
3. **Not compiled out in release.** No `NDEBUG`. Leftover `dbg!` ships and does real work. Delete before committing.

Also: `dbg!(x)` takes `x` by value, so on a non-`Copy` type it moves — `dbg!(&x)` when in doubt.

## stdout vs stderr

| Macro | Stream |
|---|---|
| `println!` | stdout |
| `eprintln!` / `dbg!` | stderr |

In GUI apps (Dioxus desktop included) stdout may be captured or redirected by the dev server while stderr reaches the terminal. If a `println!` prints nothing, try `eprintln!` before doubting the logic.

## The ladder

| Tool | Gives you | Keep? |
|---|---|---|
| `dbg!` | value + exact site, zero setup | temporary — delete |
| `eprintln!` | custom formatting, no site info | temporary |
| `log` + `env_logger` / `tracing` | levels, `RUST_LOG` filtering at runtime | yes, in real code |
| debugger (`rust-gdb`/`rust-lldb`) | breakpoints, stepping, live state | when control flow is the mystery |

`dbg!` answers *"what is this value here?"*. `tracing` answers *"what is my program doing?"*. Don't use one for the other's job.

## `Debug` vs `Display`

| | `Debug` | `Display` |
|---|---|---|
| audience | developers | users |
| `{:?}` / `{:#?}` | yes, incl. pretty-print | yes, `{}` |
| stability | none promised | semver-relevant |
| derive | yes | **no** — implement by hand |
| used by | `dbg!`, `assert_eq!`, panics | `println!("{}")` |

Hand-written `Debug` should use `f.debug_struct(..).field(..).finish()`, `f.debug_list()`, `f.debug_map()` rather than `write!` — those understand `{:#?}` and match derived output.

## Cycles

`derive(Debug)` on a structure that points back to itself recurses forever → stack overflow at runtime, not compile time. Mitigate by printing ids/names for edge targets, or storing indices into a flat `Vec` instead of references.

Never parse `Debug` output, and never put secrets in it — it lands in logs and panic messages.
