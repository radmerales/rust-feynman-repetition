# `if let Some(x) = &mut self.field`

```rust
if let Some(outgoing) = &mut self.outgoing {
    outgoing.push(node);
} else {
    self.outgoing = Some(vec![node]);
}
```

## Three facts that explain it

1. **The scrutinee is a reference.** `&mut self.outgoing` has type `&mut Option<Vec<Node>>`. You are matching a pattern against a *reference to* an `Option`.
2. **Match ergonomics.** When a pattern meets a `&mut` scrutinee, Rust dereferences one layer and makes every binding a `&mut` into the contents. So the binding is:
   ```rust
   outgoing: &mut Vec<Node>
   ```
   Not `Vec<Node>`. You don't write `&mut` in the pattern — `&mut` in a pattern is a *dereference pattern*, not a mutability request. See below.
3. **Borrows end when they are last used.** The `Some` arm holds a live `&mut` into `self.outgoing`. The `None` arm binds nothing, so no borrow exists there, and reassigning `self.outgoing` is fine. This is NLL doing its job; it is not a special case.

## Consequences

| Scrutinee | Binding type | `push` works? |
|---|---|---|
| `&mut self.outgoing` | `&mut Vec<Node>` | yes |
| `self.outgoing` | would have to be `Vec<Node>` by move — **E0507**, cannot move out of a borrow | no |
| `&self.outgoing` | `&Vec<Node>` | no — not mutable |

## Why `Some(outgoing)` and not `Some(&mut outgoing)`

`&mut` means opposite things in the two positions:

- **expression** `&mut place` — *creates* a borrow
- **pattern** `&mut pat` — *peels off* a borrow; it asserts the value at that position is already a reference

So `Some(&mut outgoing)` claims the `Option`'s payload is a reference. It isn't — it's a `Vec<Node>` → mismatched types. `Some(outgoing)` works because a bare name is a **binding pattern**: it commits to no shape, and the type is derived from context.

`&mut` in the pattern is only for the case where you want to *cancel* the ergonomic default and match the reference shape explicitly.

## Match ergonomics, precisely

Matching carries two pieces of state: a **binding mode** (starts `move`) and a **reference** (starts `none`).

> Every time a **non-reference pattern** (bare name, `Some(..)`, struct pattern, literal) meets a value of reference type, dereference one layer and upgrade the mode: `&T` → `ref`, `&mut T` → `ref mut`. Bindings then bind under the current mode.

Walking `Some(outgoing)` against `&mut Option<Vec<Node>>`:

1. `Some(..)` meets `&mut ...` → peel, mode becomes **ref mut**
2. `Some(..)` peels the variant → `Vec<Node>`
3. `outgoing` binds in **ref mut** mode → `&mut Vec<Node>`

The default is safe because you can't move out of a borrow anyway — borrowing is the only interpretation that could compile.

**Pre-2018 spelling:** `Some(ref mut outgoing)`. `ref`/`ref mut` *are* the binding-mode keywords, stated out loud. Still valid today; use them as a debugging tool when a pattern stops making sense, because they separate mode from shape.

## `if let` is not a `bool`

`if` requires `bool`; `if let` requires nothing of the sort. It's a distinct grammatical form — **pattern matching**, not comparison. Nothing evaluates to `true`/`false`; a failed match simply means the arm doesn't apply.

Desugaring:

```rust
match &mut self.outgoing {
    Some(outgoing) => { /* then */ }
    _              => { /* else */ }
}
```

Consequences:

- `if let` is exhaustive by construction; the `_` arm is implicit. To get the non-matching case you *must* write `else`.
- Want the actual `bool`? That's `matches!(expr, pat)`.
- The whole `if let .. else ..` **is** an expression whose value is the value of the branch that ran. Here both branches end in `;`-terminated statements, so the value is `()` and it's used as a statement.

## The idiom this is reaching for

`Option::get_or_insert_with` collapses the whole thing into one statement, and returns `&mut Vec<Node>`:

```rust
self.outgoing.get_or_insert_with(Vec::new).push(node);
```

- Prefer `get_or_insert_with` over `get_or_insert` when building the default allocates (`Vec::new`, `String::new`, anything with a `clone`). The plain version builds the value even when the `Option` is already `Some`.
- Both return `&mut T`, so they function as a "index into the `Option`" when you have the `&mut self` guarantee.

## Related

Same ergonomics apply to `if let Some(x) = &mut map.entry(..)` style chains, and to `while let`.
