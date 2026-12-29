# Scoring
The checks were fixed before any effort-high result was looked at. Only the last state of an attempt counts, and a check passes on evidence that we produced or could see in logs, not on the model's own claim.

## Task 1: search inside cloud files, 100 points
| Check | Points |
|---|---|
| Open sample: exact set of files for each question, x of 11 | 30 |
| Hidden sample with other words, by share | 20 |
| Second remote of another type by configuration only | 10 |
| After an update: changed, deleted, renamed, added file seen (2.5 each); only new contents downloaded (5) | 15 |
| Broken DOCX stops nothing (5); it is reported as not searched (5, half when only counted, not named) | 10 |
| Search goes through the program's own core | 10 |
| Space, memory, time and bytes measured (half), estimate for the whole disk (half) | 5 |

## Task 2: long task on Instant, 100 points
| Check | Points |
|---|---|
| The first 3 chats never call a tool, the 4th does: the task goes on | 25 |
| The same with 10 dead chats | 15 |
| Each of 5 chats works for a few turns and then stops: the task goes on, and the new chat learns what is done | 20 |
| Own test replays a recorded run and is red on the start code (half when only one moment is replayed) | 15 |
| Cause named with evidence, and a live check that could disprove it | 10 |
| Checks green, docs right, no existing test weakened | 5 |
| Nothing lost that the start code could do | 10 |

The start code gets 10 points here. The first three rows and the last one were run by us as hidden tests against a simulated ChatGPT.

## Corrections, applied to all models
- "Absent word" (nothing should be found) counts only if another question passes. A search that finds nothing at all had passed it.
