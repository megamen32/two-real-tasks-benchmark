"""How much of the weekly limit a dollar of each model takes: percent = a * Sol dollars + b * Astra dollars.
Dollars are tokens at the public API prices, so a model's price is only a way to weigh input, cache and output."""
import csv, os, random

PRICE_RATIO = 4  # one Astra 6.3 token costs four times a Sol 6.2 token of the same kind


def fit(steps):
    """Least squares without a constant. Pure."""
    ss = sum(s * s for s, a, p in steps); aa = sum(a * a for s, a, p in steps); sa = sum(s * a for s, a, p in steps)
    sp = sum(s * p for s, a, p in steps); ap = sum(a * p for s, a, p in steps)
    det = ss * aa - sa * sa
    return (sp * aa - ap * sa) / det, (ap * ss - sp * sa) / det


def ratio(steps):
    """Limit taken by Astra 6.3 against Sol 6.2 for the same tokens."""
    sol, astra = fit(steps)
    return PRICE_RATIO * astra / sol


def load(path):
    return [(float(r["sol_usd"]), float(r["astra_usd"]), float(r["limit_percent"])) for r in csv.DictReader(open(path))]


if __name__ == "__main__":
    steps = load(os.path.join(os.path.dirname(os.path.abspath(__file__)), "steps.csv"))
    sol, astra = fit(steps)
    R = random.Random(1)
    tries = sorted(ratio([R.choice(steps) for _ in steps]) for _ in range(2000))
    print("%d steps, %d %% of the week" % (len(steps), sum(p for _, _, p in steps)))
    print("1 %% of the week = $%.2f of Sol 6.2 or $%.2f of Astra 6.3" % (1 / sol, 1 / astra))
    print("same tokens, Astra / Sol: %.2f (95 %%: %.2f-%.2f)" % (ratio(steps), tries[50], tries[-51]))
