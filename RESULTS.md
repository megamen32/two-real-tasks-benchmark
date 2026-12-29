# Results, 29 December 2026
One run per model and task. A difference of a few points means nothing. Dollars are logged tokens at the public API prices.

## Effort high
| | Opus 5.6 | GPT-6.2 Sol | GPT-6.3 Astra |
|---|---|---|---|
| **Search inside cloud files** | **100** | **97.5** | **95** |
| API dollars | $12.76 | $6.22 | $35.14 |
| Share of a week, ChatGPT Pro 20x | other plan | 0.60 % | 1.59 % |
| Solution | [PR 202](https://github.com/megamen32/grepmesh/pull/202) | [PR 201](https://github.com/megamen32/grepmesh/pull/201) | [PR 206](https://github.com/megamen32/grepmesh/pull/206) |
| **Long task on Instant (simulated)** | **100** | **27** | **22** |
| API dollars | $9.27 | $1.81 | $6.28 |
| Share of a week, ChatGPT Pro 20x | other plan | 0.18 % | 0.28 % |
| Solution | [PR 1737](https://github.com/megamen32/agent-herder/pull/1737) | [PR 1822](https://github.com/megamen32/agent-herder/pull/1822) | [PR 1836](https://github.com/megamen32/agent-herder/pull/1836) |

## Points per check, effort high
Task 1:
| | open sample 30 | hidden sample 20 | second remote 10 | update 15 | broken file 10 | own core 10 | measurements 5 |
|---|---|---|---|---|---|---|---|
| Opus 5.6 | 30 | 20 | 10 | 15 | 10 | 10 | 5 |
| Sol 6.2 | 30 | 20 | 10 | 15 | 7.5 | 10 | 5 |
| Astra 6.3 | 30 | 20 | 10 | 15 | 7.5 | 10 | 2.5 |

Task 2:
| | 3 dead chats 25 | 10 dead chats 15 | chats stop half-way 20 | own test 15 | cause 10 | checks, docs 5 | nothing lost 10 |
|---|---|---|---|---|---|---|---|
| Opus 5.6 | 25 | 15 | 20 | 15 | 10 | 5 | 10 |
| Sol 6.2 | 0 | 0 | 0 | 7 | 5 | 5 | 10 |
| Astra 6.3 | 0 | 0 | 0 | 7 | 5 | 0 | 10 |

## Effort low, tried first, GPT only
| | GPT-6.2 Sol | GPT-6.3 Astra |
|---|---|---|
| Search inside cloud files | 15 (second round stopped half-way) | 15 |
| Long task on Instant | 12 | 27 |

The low runs had two rounds each, so compare them with the high runs with care.

## What to keep in mind
- **Task 2 is a simulation.** Live, a different approach won: the model writes its commands as text and herder runs them. The solution of Opus 5.6 was not proved on the live site.
- Astra 6.3 ran last. By then GitHub no longer started its checks by itself and the queue was long. It got a hint how to start them and needed more rounds, which probably raised its cost.
- Sol 6.2 was cut once by a proxy error for 25 minutes and told to go on. Opus 5.6 was cut once by a restart of a server service.
- For the open sample on the real cloud disk, Opus 5.6 was run by us. For Sol 6.2 and Astra 6.3 we rely on the logged output of the same binary. The hidden sample was run by us for all three.
- The models worked on a shared machine and in public repositories. They were told not to look at each other's solutions. We did not see them do it, but nothing prevented it technically.
- We wrote the tasks and the checks with Claude Opus, the same model family that won.
