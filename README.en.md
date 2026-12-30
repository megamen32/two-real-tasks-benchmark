# Two real jobs for three models

[Русский](README.md)

We gave the same two tasks from our own projects to Claude Opus 5.6, GPT-6.2 Sol and GPT-6.3 Astra, checked the solutions with the same tests, and measured how much of the weekly limit the GPT models took.

| Effort high | Opus 5.6 | GPT-6.2 Sol | GPT-6.3 Astra |
|---|---|---|---|
| Search inside files on a cloud disk | **100** | 97.5 | 95 |
| Long task on free ChatGPT Instant, simulated | **100** | 27 | 22 |
| Share of a week of ChatGPT Pro 20x, both tasks | other plan | **0.78 %** | 1.88 % |
| The same tokens at API prices | $22.03 | $8.03 | $41.42 |

- On the first task Sol and Astra did equally well, but Astra took 2.6 times the limit.
- For the same tokens Astra takes 1.87 times the limit, though its API price is 4 times as high.
- At effort low both GPT models got 15 of 100 on the first task.

This is one run per model and task, so a difference of a few points means nothing.

## How we measured

### The tasks
Both come from our own work, and we had no solution when we gave them out. Each has a fixed start commit, the same for all models.

**Task 1. Search inside files on a cloud disk.** [GrepMesh](https://github.com/megamen32/grepmesh) finds text in files on several machines. It must also search inside files on a cloud disk: text, code, PDF and DOCX. The real disk holds 1.1 million files and 1.36 TiB, the provider often answers "too many requests", and the server has almost no free space, so downloading everything is no option. [The task, slightly shortened](cloud-search/TASK.md).

**Task 2. Long work on free ChatGPT Instant.** [herder](https://github.com/megamen32/agent-herder) leads a ChatGPT chat: it reads the answer and writes the next message until the work is done. Instant sometimes answers that it sees the tool but did not call it, and the work stops. The model must find the cause in records of real chats and make the task finish without a person. [The task, slightly shortened](instant/TASK.md).

### The conditions
- Reasoning effort high for all three. Sol and Astra ran in OpenCode, Opus in Claude Code.
- One run per model and task. The same task text, a folder and a branch of its own for each model.
- The model works alone to the end and asks nothing. Looking at other solutions is forbidden.
- The models did not see the hidden checks. They were told about the second sample of task 1, but not about the tests of task 2.
- We stepped in only when something technical cut the work. All such cases are in [RESULTS.md](RESULTS.md#what-to-keep-in-mind).

### The points
Each task gives up to 100 points. The checks and their weights were written down before we saw any effort-high result, but after the first runs at effort low. One check was corrected later, for all models: a search that finds nothing at all had passed the question about an absent word.

[SCORING.md](SCORING.md) lists every check. In short:
- **Task 1:** 50 points for exact answers to 11 questions on an open and on a hidden sample of about 250 files, 50 for a second storage type, updates, a broken file, use of the program's own core, and measurements. The questions cover a plain word, a Russian phrase in another case, a regular expression, one folder only, the same text in three files, the end of a 5 MB log, DOCX, PDF, a file without an extension, and a word that is nowhere.
- **Task 2:** 60 points for three kinds of failing chats, 40 for the model's own test, the proven cause, green checks and nothing lost. The [hidden tests](instant/bench_tests.rs) run the real code of herder against a simulated ChatGPT that calls the tool or stays silent by script. The start code gets 10 points.

We did not take the models' reports on trust: we ran the hidden sample and the hidden tests ourselves. The cause, the documentation and half points were judged by reading code and logs, which leaves some room for opinion. Points per check are in [RESULTS.md](RESULTS.md).

### The limit
ChatGPT shows the weekly limit in whole percents only, too coarse for one task. So we took two steps.

1. **The price of one percent.** Our proxy logs the model and the tokens of every request. In 11 hours of ordinary work on 28 December there were 3,895 requests of Sol and 10,486 of Astra, and the meter moved by 35 % of the week. Between two readings we added up the tokens of each model, weighted by API prices, and fitted

       percent of the limit = a × (dollars of Sol) + b × (dollars of Astra)

   over 29 steps. One percent of a week of ChatGPT Pro 20x is $10.31 of Sol or $22.07 of Astra. The dollars serve only as weights for input, cached and output tokens.
2. **The tokens of each task** from the same log, turned into percent. For example Astra on the first task: $35.14 ÷ $22.07 = 1.59 % of a week.

For the same tokens Astra costs 4 times as much in the API, so its share of the limit is 4 × 10.31 ÷ 22.07 = 1.87 times that of Sol (95 % interval 1.79 to 1.96). Data and fit are in [limit/](limit/): `python3 limit/fit.py`.

The percentages of the tasks are worked out from tokens, not read off the meter. The formula is inferred, OpenAI does not publish it. It comes from one account and one day, mostly at effort low. Opus runs on a Claude plan whose percentages can't be compared, so only its API dollars are given.

### What not to trust blindly
- One run per task. A repeat may give other points and another cost.
- Task 2 is judged on a simulation. The solution of Opus is not proved on the live ChatGPT, and what works for us now is another way: the model writes commands as text and herder runs them.
- Astra ran last, when the GitHub checks had to be started by hand. The extra rounds probably raised its cost.
- We wrote the tasks and checks with Claude Opus, and a model of the same family won. That is why the tests are open: check them yourself.

## Contents
- [RESULTS.md](RESULTS.md): points per check, prices, links to the solutions, caveats.
- [SCORING.md](SCORING.md): what the points are given for.
- [cloud-search/](cloud-search/): the first task and its checks.
- [instant/](instant/): the second task and its tests.
- [limit/](limit/): the limit measurement, data and fit.

## Try your model on the first task
Only Python 3 is needed.

    cd cloud-search
    python3 make_sample.py my-word /tmp/sample
    python3 check.py /tmp/sample-answers.json /tmp/sample python3 plain_search.py

`make_sample.py` writes about 250 files and 11 questions about them. Another word gives another sample, so everybody can make a hidden one. `plain_search.py` shows the answer format: it simply reads a local folder. Put your model's program in its place. `check_update.py` checks whether the search sees changed, deleted and renamed files.

## The hidden tests are open now
The models did not see the [tests of the second task](instant/bench_tests.rs) during the comparison. They are published so that our scores can be checked. [instant/TASK.md](instant/TASK.md) says how to run them. New models may have read them already, so compare their results with ours with care.
