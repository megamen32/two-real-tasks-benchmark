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

This is one run per model and task. A difference of a few points means nothing. Please read the other caveats in [RESULTS.md](RESULTS.md).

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
