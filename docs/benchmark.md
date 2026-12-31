# Benchmark: loading every note or opening the right one

Measured on 2026-12-31 with Claude Code 2.1.226, Claude Haiku 4.5 and Claude Sonnet 5, on Windows 11.

## Result

Opening notes through Trailnote kept 71% (Haiku) to 77% (Sonnet) fewer tokens in context than loading every note. It also missed answers that loading everything never missed.

Haiku 4.5:

| Way to the notes | Right answers | Said it is not there | Context, median | Context, max | Input sent, median | Seconds, median |
|---|---|---|---|---|---|---|
| No notes, best guess | 6/40 | 0/8 | 229 | 243 | 229 | 4.3 |
| Every note in the prompt | 40/40 | 8/8 | 14,726 | 14,759 | 14,726 | 6.7 |
| Index, then `Read` and `Grep` | 36/40 | 8/8 | 12,563 | 17,930 | 22,483 | 11.6 |
| Index, then Trailnote MCP | 35/40 | 8/8 | 4,258 | 14,285 | 10,012 | 6.8 |

Sonnet 5:

| Way to the notes | Right answers | Said it is not there | Context, median | Context, max | Input sent, median | Seconds, median |
|---|---|---|---|---|---|---|
| No notes, best guess | 7/40 | 0/8 | 251 | 264 | 251 | 3.2 |
| Every note in the prompt | 40/40 | 8/8 | 17,371 | 17,384 | 17,371 | 1.9 |
| Index, then `Read` and `Grep` | 39/40 | 8/8 | 6,936 | 17,934 | 15,680 | 4.9 |
| Index, then Trailnote MCP | 38/40 | 7/8 | 3,928 | 6,652 | 6,749 | 4.1 |

- **Context** is the size of the last request: what fills the context window when the answer comes.
- **Input sent** adds up every request of the run. Each tool call sends the conversation again, mostly from the cache.

## What went wrong

- Haiku answered 4 of 40 questions with "not in the notes" without looking anything up. Both questions are about Trailnote's own limits. It did the same with one of them when it had `Read` and `Grep`.
- A Vietnamese question about an app that exits with "resource in use" failed 3 of 4 times. The note quotes the error in English. The search found the Vietnamese words spread over another long note, and the model took a wrong cause from there. Searching for `resource in use` or `app thoát ngay` finds the right note.
- One Sonnet answer said in its own words that the notes do not name the person asked about. It counts as wrong because it did not use the required phrase.

## When loading everything is better

- The notes are short. Here all of them are 37 KB.
- One session needs many different notes. With Haiku, each question added about 2,100 tokens on average, so after about six questions on different notes the context would be as large as with every note loaded. This is worked out from the averages, not measured.

## How it was measured

- Notes: this repository's `.memory/` at commit `9cdfccd`, nine notes, mostly in Vietnamese.
- Questions: 20 with an answer in the notes and 4 without, in `bench/questions.json`. Each was asked twice per model, every time in a new session.
- An answer is right when it matches a pattern, such as `core:window:allow-destroy`. For the 4 questions without an answer, the model has to say that it is not in the notes. The script first checks that each pattern matches its note.
- Personal settings, hooks, memory and other MCP servers were left out. The prompt with the index also had this repository's `AGENTS.md`.
- Every answer, tool call and token count is in `bench/results/`.

After the run, one pattern was corrected because it refused "100 milliseconds" where it accepted "100 ms". The saved answers were marked again with it. One Haiku answer with `Read` and `Grep` changed to right.

## Limits

- One project, 24 questions, one agent. A difference of one or two answers between two rows says nothing.
- The person who wrote the questions had read the notes. The questions use other words than the notes where possible.
- Each session holds a single question and no other work.

## Run it again

```sh
cargo build -p trailnote-cli
node bench/run.mjs --model haiku --repeat 2 --out bench/results/haiku.jsonl
```

It needs Node 22 and a signed-in `claude`, and uses your own Claude quota. `--project <folder> --questions <file>` runs it on another project.
