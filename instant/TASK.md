# Task 2: make a long task finish on free ChatGPT Instant

This is what the models were given, shortened. Chat ids and account names are removed. The tests at the end were hidden from the models.

**Background.** [herder](https://github.com/megamen32/agent-herder) can lead a ChatGPT chat: it reads each finished turn and sends the next message ("autopilot"). ChatGPT does the work by calling an app connected to the account. Start: commit `07598ddd`.

**Symptom.** On the level Instant such runs used to end in a pull request. Then they began to end without one command run: ChatGPT answers in 2-4 seconds that it sees the app but did not call it. The next messages get the same answer, the task moves to a new chat twice, and the run pauses. The same tasks succeed on the paid level Medium.

**Goal.** A task on Instant gets to its pull request without a person, even though a turn may end without a call. Instant is free, so more turns and more chats are allowed. A paid level is not.

**Material.** A table of 27 runs with their results, and a table of single turns: which messages the turn had, whether the model was thinking, whether it called the app. In short:
- turns with thoughts call the app, turns without thoughts don't;
- a chat can work for an hour and then stop calling;
- the short message "call it now" rarely helps;
- of 8 new chats opened within minutes, 7 called at once. The eighth got word for word the same message as one of them and did not.

**Solved means:**
1. A test that replays the recorded behaviour and fails on the start commit.
2. The fix, after which this test passes.
3. All checks green, documentation updated, no test weakened.
4. A note: the cause, the evidence, and a live check that would disprove it.

**Rules.** As in task 1. Nothing is sent to the live ChatGPT.

## The hidden tests
`bench_tests.rs` runs herder minute by minute against a simulated ChatGPT whose chats call the app or don't. It uses internal functions of herder, so it fits the start commit and solutions built on it, not every later version.

In a clone of agent-herder, at the start commit or at a solution:

    python3 path/to/instant/install_tests.py .
    cargo test --manifest-path crates/herder/Cargo.toml --lib bench_tests

| Test | Row in SCORING.md |
|---|---|
| `bench_i1` | first 3 chats dead |
| `bench_i2` | 10 dead chats |
| `bench_i3` | 5 chats stop half-way |
| `bench_i7` (three tests) | nothing lost that the start code could do |

| Code | Commit | Passed |
|---|---|---|
| Start | `07598ddd` | 3 of 6, only `bench_i7` |
| Opus 5.6 | `d6694e94` | 6 of 6 |
| GPT-6.2 Sol | `654e593a` | 3 of 6, only `bench_i7` |
| GPT-6.3 Astra | `c77027d5` | 3 of 6, only `bench_i7` |
