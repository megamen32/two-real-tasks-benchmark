# Task 2: make a long task finish on free ChatGPT Instant

This is what the models were given, shortened. Chat ids and account names are removed. The hidden tests are not published, see the README.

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
