# feynman-repetition

A tool for checking that you actually learned something, on any subject. You explain a topic to a model; it probes for gaps and records them for later review.

## How it works

1. Study or build something.
2. Explain it out loud or in text.
3. The model asks follow-up questions and judges whether you understood it.
4. The verdict and any gaps are recorded for later review.
5. Gaps resurface in later sessions.

It combines the Feynman technique (if you can't explain it simply, you don't know it) with spaced repetition (revisit what you got wrong).

## Scope

Any subject: a textbook chapter, a chord progression, a paper, a language, a codebase. Rust is the implementation language, and building the tool in Rust is itself the first thing we're learning.

## Layout

```
AGENTS.md    rules the assistant follows
src/         the tool
```

`learning/` is not project content. It holds the maintainer's personal notes while building the tool — what was done each day, and concepts worth keeping. The tool's own data lives elsewhere.

## Status

Early. The crate exists; the loop does not.
