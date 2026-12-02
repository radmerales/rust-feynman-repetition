# Layered architecture (ports and adapters)

## The one rule

Dependencies point **inward**. The center of the program knows nothing about files, HTTP, or windows.

```
main / UI      composition root: picks implementations, wires them
   |
adapters   →   ports   →   domain
(files,http)  (traits)  (pure types + rules)
   |
  app ────────┘  (the loop; speaks domain types, calls ports)
```

- **domain** — types and rules only. No `std::fs`, no network, no clock hidden inside. Pure functions in, pure functions out.
- **ports** — traits at the seam, e.g. `ModelClient`, `GapStore`. Two implementations each are the justification: real and fake.
- **adapters** — the ugly world: paths, JSON, status codes, retries, timeouts. Also where wire formats are parsed.
- **composition root** — the only place that knows both sides exist.

## Why it pays

The session loop can run **offline against canned answers**. Prompt iteration becomes deterministic and instant instead of one API call per attempt. Bugs become unambiguous: a network bug is in an adapter, a judgment bug is in the domain.

## How a workspace enforces it

`core` does **not** list `dioxus` as a dependency, so `use dioxus::...` inside `core` cannot compile. That's not discipline, it's the compiler. Same reason `cargo test -p core` works on a machine with no GUI libraries installed.

## Where the rule breaks (the useful part)

- A trait with exactly one implementation and no planned second is a function with extra steps. Don't write `LogWriter`.
- Don't make the scheduler a trait. Make it a function.
- Domain types decorated with `serde` derives are a small, usually acceptable leak. Adapter-owned DTOs are purer and cost conversion code. Try the leak first.

## Rust-specific consequence

Async tasks in a UI framework must be `'static` and usually `Send`. So **port signatures take owned data** — `String`, `Vec<T>`, never a `&str` borrowed from UI state. Design for that early; retrofitting `'static` bounds means touching every signature.
