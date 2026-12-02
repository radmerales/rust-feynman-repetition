# rust-feynman-repetition

A Rust project for learning Rust the slow way: you write the code, and a conversational AI checks whether you actually understood it.

## The idea

Talking about code is easy. Explaining it from memory, simply, without hand-waving, is not. This project is a place to do the uncomfortable version.

You talk (or type) about what you built and why. The model listens, asks follow-up questions, and decides whether you demonstrated understanding or just recited syntax. Whatever the verdict, it gets written down, so the gaps you papered over come back around later.

Two older ideas stitched together:

- **Feynman technique** — if you can't explain it plainly, you don't know it yet.
- **Spaced repetition** — things you got wrong should reappear, not be forgotten.

## What it should do

1. **Converse** — take a spoken or typed explanation of the Rust you wrote today.
2. **Assess** — probe with questions that can't be answered by pattern-matching: why this borrow instead of that one, what breaks if this line moves, what the compiler was actually complaining about.
3. **Record** — write a short verdict into `learning/` and tag the concepts that need another pass.
4. **Resurface** — bring back the shaky concepts on a later session instead of starting fresh.

## The loop

```
work on a Rust exercise by hand
        |
explain it to the model
        |
model probes for gaps
        |
verdict + gaps logged in learning/
        |
gaps resurface on a later pass
```

## Repo layout

```
AGENTS.md    rules the AI assistant follows
learning/
  log/       one markdown file per day: what we did, what broke, what stuck
  learn/     concise notes on concepts worth instilling, with examples
```

## Status

Early. There is no Rust code yet, and that is deliberate: the crate gets written by the person learning Rust, not by the assistant. The assistant sets up the scaffolding, keeps the logs, and asks the questions.
