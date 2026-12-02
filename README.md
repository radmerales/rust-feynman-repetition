# feynman-repetition

A tool for proving to yourself that you actually learned something — about any subject, not just code.

## The idea

Talking about a topic is easy. Explaining it from memory, plainly, without hand-waving, is not. This project makes you do the uncomfortable version, and remembers where you slipped.

You talk (or type) about something you just studied or built. A model listens, asks follow-up questions, and decides whether you demonstrated understanding or just recited vocabulary. Whatever the verdict, it gets written down, so the gaps you papered over come back around later.

Two older ideas stitched together:

- **Feynman technique** — if you can't explain it plainly, you don't know it yet.
- **Spaced repetition** — what you got wrong should reappear, not be forgotten.

The subject is open: a Rust borrow checker, a chapter of a chemistry textbook, a chord progression, a database internals paper, a language you're learning, an unfamiliar codebase. Nothing in the loop is specific to programming.

## What it should do

1. **Converse** — take a spoken or typed explanation of whatever you just learned.
2. **Assess** — probe with questions that can't be answered by pattern-matching: why this instead of that, what happens if you change this part, what is the concept actually for.
3. **Record** — write a short verdict into `learning/` and tag the concepts that need another pass.
4. **Resurface** — bring back the shaky concepts on a later session instead of starting fresh.

## The loop

```
study / practice something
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
AGENTS.md    rules the assistant follows
learning/
  log/       one markdown file per day: what we covered, what broke, what stuck
  learn/     concise notes on concepts worth instilling, with examples
src/         the tool itself
```

## Why Rust

The tool is subject-neutral, but the thing building it is not. Writing it in Rust is the first course of study: ownership, error handling, traits, file I/O, whichever async story we settle on — every piece of the tool doubles as a lesson in the language.

That is the point. A project about making learning visible should be built in a language that refuses to let you fake it. The first subject the tool gets pointed at will very likely be Rust itself, which makes this repo both the instrument and the experiment.

## Status

Early. The crate exists but the loop does not yet.
