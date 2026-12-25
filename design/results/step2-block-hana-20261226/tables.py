# Tables for step 2's block fix on hana: python3 tables.py [results]
# Per case and build kind, main's median time and the branch's median
# per-round time ratio to main, with its range, positive slower; per
# placement for the shifted cases; front-end counters per message for
# text-mixed, medians over repeats.
import json, sys, glob, os, statistics as st
from collections import defaultdict

root = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "results")
TIME = {"session": "ns_per_message", "fanout": "ns_per_send", "files": "seconds",
        "shift": "ns_per_send", "session-shift": "ns_per_message"}

def pct(x):
    return f"{(x - 1) * 100:+.1f}%"

def load(family):
    data = defaultdict(lambda: defaultdict(dict))  # (kind, label) -> build -> round -> value
    alloc = defaultdict(set)
    for path in glob.glob(f"{root}/{family}/*.jsonl"):
        kind, n = os.path.basename(path)[:-6].rsplit("-", 1)
        for line in open(path):
            r = json.loads(line)
            data[(kind, r["label"])][r["build"]][int(n)] = r[TIME[family]]
            for k, v in r.items():
                if k.startswith("allocations"):
                    alloc[(kind, r["label"], r["build"])].add(v)
    return data, alloc

def ratios(b):
    return [b["branch"][n] / b["main"][n] for n in b["main"] if n in b["branch"]]

for family in ("session", "fanout"):
    data, alloc = load(family)
    print(f"\n## {family}\n\n| case | build | main | branch | range |\n| --- | --- | --- | --- | --- |")
    for kind, label in sorted(data, key=lambda k: (k[1], k[0])):
        b = data[(kind, label)]
        r = ratios(b)
        print(f"| {label} | {kind} | {st.median(b['main'].values()):.4g} | {pct(st.median(r))} | {pct(min(r))}…{pct(max(r))} |")
    differing = [(k, l) for (k, l, bld) in alloc if bld == "main" and alloc[(k, l, "main")] != alloc.get((k, l, "branch"))]
    print(f"\nallocation series differing from main: {len(differing)}")
    for k, l in sorted(differing):
        print(f"- {l} {k}: main {sorted(alloc[(k, l, 'main')])}, branch {sorted(alloc[(k, l, 'branch')])}")

for family in ("session-shift",):
    data, _ = load(family)
    cases = defaultdict(dict)  # (kind, case) -> shift -> ratio
    for (kind, label), b in data.items():
        _, case, shift = label.split()
        cases[(kind, case)][int(shift)] = st.median(b["branch"][n] for n in b["branch"]) / st.median(b["main"][n] for n in b["main"])
    shifts = sorted({s for v in cases.values() for s in v})
    print(f"\n## {family}: branch against main at each placement, medians over rounds\n")
    print("| case | build | median | " + " | ".join(str(s) for s in shifts) + " |\n|" + " --- |" * (len(shifts) + 3))
    for kind, case in sorted(cases, key=lambda k: (k[1], k[0])):
        v = cases[(kind, case)]
        print(f"| {case} | {kind} | {pct(st.median(v.values()))} | " + " | ".join(pct(v[s]) for s in shifts) + " |")

print("\n## front end, per message or send, medians over three repeats\n")
EVENTS = ["cycles", "instructions", "idq.mite_uops", "idq.dsb_uops", "dsb2mite_switches.penalty_cycles",
          "frontend_retired.dsb_miss", "dsb2mite_switches.count", "idq_uops_not_delivered.core"]
values = defaultdict(lambda: defaultdict(list))  # (case, kind, build) -> event -> [per unit]
for path in glob.glob(f"{root}/frontend/*.txt"):
    kind, build, binary, case, group, n = os.path.basename(path)[:-4].split("-")
    output = json.load(open(path[:-4] + ".json"))
    units = output.get("sent") or output["messages"]
    for line in open(path):
        p = line.strip().split(",")
        if len(p) > 2 and p[0].isdigit():
            event = p[2].split(":")[0]
            if group == "g1" or event not in ("cycles", "instructions"):
                values[(binary + " " + case.replace("_", "/"), kind, build)][event].append(int(p[0]) / units)
print("| case | build kind | build | " + " | ".join(EVENTS) + " |\n|" + " --- |" * (len(EVENTS) + 3))
for key in sorted(values, key=lambda k: (k[0], k[1], k[2] != "main")):
    v = values[key]
    print(f"| {key[0]} | {key[1]} | {key[2]} | " + " | ".join(f"{st.median(v[e]):.1f}" if e in v else "" for e in EVENTS) + " |")
