# Reading `git status` codes

`git status --porcelain` prints two columns: **index** (staged) then **worktree** (unstaged).

```
XY path
```

- `X` = what the index holds vs `HEAD`
- `Y` = what the file on disk holds vs the index

## Common pairs

| Code | Meaning |
|---|---|
| `??` | untracked |
| ` M` | modified, not staged |
| `M ` | staged |
| `D ` | staged deletion |
| ` R` | rename staged, then modified on disk |
| `RD` | **rename staged, target deleted on disk** |

## The confusing one: `RD`

After `git mv src/main.rs core/src/main.rs` and then deleting `core/src/main.rs`:

```
RD src/main.rs -> core/src/main.rs
```

Git still believes a rename to that path is staged, but the destination no longer exists. Nothing is corrupt; the index is just holding a plan the worktree doesn't match.

`git add -A` reconciles it into "old path deleted, new path never existed".

## Why this matters

A half-finished `git mv` makes the repo *look* broken — files that "should be there" aren't, and ones that should be gone still are. The fix is never to re-do the moves by hand; it's to look at both columns and let `git add -A` settle the difference.
