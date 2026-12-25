# Tables for the step-2 hana round: python3 tables.py [results]
# Per case and build kind, main's median time, and branch and release as the
# median of their per-round time ratios to main, with those ratios' range.
# Time is seconds for base-scheduler's cases, ns per operation, unit, message
# or send elsewhere; positive is slower. Then shift medians over placements,
# and instructions per unit from two run lengths.
import json, sys, glob, os, statistics as st
from collections import defaultdict

root = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "results")
TIME = {"sched": "seconds", "micro": "ns_per_op", "bodies": "ns_per_unit", "session": "ns_per_message", "fanout": "ns_per_send"}

def load(family):
    data = defaultdict(dict)  # (kind, label) -> build -> {round: value}
    alloc = defaultdict(set)
    for path in glob.glob(f"{root}/{family}/*.jsonl"):
        kind, n = os.path.basename(path)[:-6].split("-")
        for line in open(path):
            r = json.loads(line)
            data[(kind, r["label"])].setdefault(r["build"], {})[int(n)] = r[TIME[family]]
            for k, v in r.items():
                if k.startswith("allocations") and v:
                    alloc[(kind, r["label"], r["build"])].add(v)
    return data, alloc

def pct(x):
    return f"{(x - 1) * 100:+.1f}%"

for family in TIME:
    data, alloc = load(family)
    print(f"\n## {family}\n\n| case | build | main | branch | branch range | release | release range |\n| --- | --- | --- | --- | --- | --- | --- |")
    for (kind, label) in sorted(data, key=lambda k: (k[1], k[0])):
        b = data[(kind, label)]
        main = b["main"]
        row = [label, kind, f"{st.median(main.values()):.4g}"]
        for v in ("branch", "release"):
            ratios = [b[v][n] / main[n] for n in main if n in b[v]]
            row += [pct(st.median(ratios)), f"{pct(min(ratios))}…{pct(max(ratios))}"]
        print("| " + " | ".join(row) + " |")
    for k, v in sorted(alloc.items()):
        print(f"allocations {k}: {sorted(v)}")

print("\n## shift (aligned, median over placements of median over rounds)\n\n| case | main | branch | release | branch worst placement | release worst placement |\n| --- | --- | --- | --- | --- | --- |")
shift = defaultdict(lambda: defaultdict(list))
for path in glob.glob(f"{root}/shift/*.jsonl"):
    for line in open(path):
        r = json.loads(line)
        case = r["label"].split()[1]
        shift[(case, r["shift"])][r["build"]].append(r["ns_per_send"])
cases = sorted({c for c, _ in shift})
for c in cases:
    places = sorted(s for cc, s in shift if cc == c)
    med = {v: [st.median(shift[(c, s)][v]) for s in places] for v in ("main", "branch", "release")}
    rel = {v: [x / m for x, m in zip(med[v], med["main"])] for v in ("branch", "release")}
    print(f"| {c} | {st.median(med['main']):.3g} | {pct(st.median(rel['branch']))} | {pct(st.median(rel['release']))} | {pct(max(rel['branch']))} | {pct(max(rel['release']))} |")

print("\n## instructions and cycles per unit\n\n| case | build kind | main | branch | release |\n| --- | --- | --- | --- | --- |")
def counts(path):
    out = {}
    for line in open(path):
        p = line.strip().split(",")
        if len(p) > 2 and p[0].isdigit():
            out[p[2].split(":")[0]] = int(p[0])
    return out
cells = defaultdict(dict)
for path in glob.glob(f"{root}/counts/*-1000000.txt"):
    name = os.path.basename(path)[:-len("-1000000.txt")]
    fam, kind, build, case = name.split("-", 3)
    a, b = counts(path), counts(path.replace("-1000000.txt", "-3000000.txt"))
    cells[(f"{fam} {case}", kind)][build] = f"{(b['instructions'] - a['instructions']) / 2e6:.1f} i, {(b['cycles'] - a['cycles']) / 2e6:.1f} c"
for k in sorted(cells):
    print(f"| {k[0]} | {k[1]} | " + " | ".join(cells[k].get(v, "") for v in ("main", "branch", "release")) + " |")
