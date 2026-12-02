# Speech-to-text: where the seams go

## Split the problem in two, not one

"Speech to text" is two subsystems with a buffer between them:

```
microphone ──► audio capture ──► [f32 samples, 16 kHz mono] ──► transcriber ──► String
              (device, rate,               (the seam that
               channel layout)              makes both testable)
```

If you make one `SpeechToText` port, you can only test it with a real mic and a real
model. Two ports means each half has a fake.

So: **get audio into a file first, transcribe the file second.** Never debug both
at once. A `.wav` on disk is the only artifact that lets you re-run transcription
without re-speaking.

## Port shapes

- `AudioSource` — produce 16 kHz mono `f32` samples. Blocking pull (`record()` →
  `Vec<f32>`) is the easiest to fake from a wav file. Push/callback only when you
  need live level meters.
- `Transcriber` — `&mut self` (engines keep per-call state), returns
  `Result<String, TranscribeError>`. Add a `Transcript { text, segments, language,
  confidence }` struct only when you actually consume timestamps. Don't model it
  up front.

## Batch vs streaming: pick the port shape first, it's the expensive choice

There are two incompatible shapes and you cannot retrofit one into the other
without touching every caller.

| | batch | streaming |
|---|---|---|
| port | `transcribe(&mut self, audio: &[i16]) -> Result<String, E>` | `push(frame)` + events out, or a blocking `run(frames_in, events_out)` |
| pairs with | local whisper, Deepgram pre-recorded, any cloud `/transcribe` | Deepgram live WS, sherpa-rs, whisper chunked |
| you get | text after it's done | partial text, live level meter, cancel mid-utterance |
| you pay | nothing | socket state machine, generation counters, reconnect, flush protocol |

**Ask what the user sees, not what the transport does.** LearnHarness streams
audio over a WebSocket — and then buffers every final and appends the transcript
**once, when dictation ends**. No interim text is shown at all. So it pays the
entire streaming price to draw a level meter, and presents a batch result.

Consequence: start batch. If the meter or mid-utterance cancel becomes the thing
you actually miss, add a **second** port for live capture instead of reshaping the
first one.

## Transport ≠ result shape

In a desktop app the API key is already in your process, so the "mint a short-lived
token" dance exists only to keep a key out of a *browser*. If you ship desktop-only,
the raw key in an `Authorization: Token <key>` header is the same security
posture with less machinery. Revisit only when a web build exists.

`TranscribeError` is the whole point of the port: adapters map vendor errors
(`ModelMissing`, `AudioTooShort`, `Engine(String)`, `Io`) into **your** enum. The
domain never sees an HTTP status code or a whisper exit code.

Both ports pass the two-implementation rule from [[layered-architecture]]:
real + fake, so both are justified.

## Sample-rate reality

Devices hand you 44.1 or 48 kHz, often interleaved stereo. Whisper and most
engines want **16 kHz mono f32 in `[-1.0, 1.0]`**. That means:

- de-interleave channels (average them, or take one)
- divide integer samples by `i16::MAX` / `i32::MAX` to normalize
- resample 48k → 16k (`rubato`), not naive decimation

This is the #1 source of "transcription is garbage but the mic works" bugs.

## Threading: the honest constraint

Model inference is CPU-bound and takes seconds. It must not run on the UI thread.

- The engine handle is **not** `Sync` (state is mutable scratch memory). Own it on a
  dedicated worker thread and talk over a channel; don't stuff it behind a `Mutex`
  and call it from many places.
- The port stays **sync** so it's testable; the UI wraps it in `spawn_blocking` (or
  a plain `std::thread` + `mpsc`) and receives a message.
- Port signatures take **owned** data, per the note in
  [[layered-architecture]] — a UI thread will hand you a `Vec<f32>` it no longer needs.

## Failure modes to design for now, not later

- **No microphone / no permission** — must be a typed error, not a panic.
- **Silence hallucinates.** Whisper invents "Thank you." / "Subtitles by …" on quiet
  audio. Gate with a voice-activity detector or an energy threshold, and drop
  results with no speech probability.
- **Model file missing.** ~150 MB (`base.en`) to ~470 MB (`small.en`); it is not in
  git. Resolve it from `XDG_DATA_HOME` or a gitignored `models/`, and fail with a
  message that says where to put it.
- **Jargon bias.** An `initial_prompt` seeded with your domain vocabulary
  ("borrow checker", "trait object", "monomorphization") measurably improves recall
  on exactly the words your app is about.
- **Latency vs accuracy.** Push-to-talk (record the whole answer, transcribe at the
  end) is one code path and fine for 20–60 s answers. Streaming partials need a
  different engine class entirely. Ship the first, then decide.
