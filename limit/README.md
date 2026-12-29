# How much of the weekly limit does a model take?
ChatGPT Pro shows the weekly limit in whole percents. Our proxy logs the model and the tokens of every request. Between two changes of the percent we add up the tokens of both models, weighted by the public API prices, and fit

    percent = a * (dollars of Sol 6.2) + b * (dollars of Astra 6.3)

`steps.csv` holds the 29 steps, `python3 fit.py` prints:

    1 % of the week = $10.31 of Sol 6.2 or $22.07 of Astra 6.3
    same tokens, Astra / Sol: 1.87 (95 %: 1.79-1.96)

Prices per 1M tokens, input / cached / output: Sol 6.2 $2 / 0.10 / 10, Astra 6.3 $8 / 0.40 / 40. So Astra costs 4 times as much in the API, but takes only 1.87 times the limit.

- One account (Pro, 20x), one day (28 December 2026, 00:00-11:00 Moscow time), 35 % of the week, 3,895 requests of Sol and 10,486 of Astra, mostly at effort low.
- The formula is inferred, not published. OpenAI can change it at any time.
- "Same tokens" is not "same task". For tasks see [RESULTS.md](../RESULTS.md).
- Both models may work at once: every request is logged with its model.
