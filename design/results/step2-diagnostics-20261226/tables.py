# Tables for step 2's diagnostic round on hana: python3 tables.py [results]
# The small kept sessions' time, per case and build kind, main's median and
# each branch version's median per-round ratio to main, with its range,
# positive slower; then counters per message or send, medians of three
# repeats, from files named kind-build-bin-case-group-n.
import json, sys, glob, os, statistics as st
from collections import defaultdict

root = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "results")

def pct(x):
    return f"{(x - 1) * 100:+.1f}%"

data = defaultdict(lambda: defaultdict(dict))
for path in glob.glob(f"{root}/session/*.jsonl"):
    kind, n = os.path.basename(path)[:-6].rsplit("-", 1)
    for line in open(path):
        r = json.loads(line)
        data[(kind, r["label"])][r["build"]][int(n)] = r["ns_per_message"]
print("## session time\n\n| case | build kind | main ns | prefix | prefix range | fixed | fixed range | fixed against prefix |\n| --- | --- | --- | --- | --- | --- | --- | --- |")
for kind, label in sorted(data, key=lambda k: (k[1], k[0])):
    b = data[(kind, label)]
    row = [label, kind, f"{st.median(b['main'].values()):.2f}"]
    for v in ("prefix", "fixed"):
        r = [b[v][n] / b["main"][n] for n in b["main"]]
        row += [pct(st.median(r)), f"{pct(min(r))}…{pct(max(r))}"]
    r = [b["fixed"][n] / b["prefix"][n] for n in b["main"]]
    row.append(f"{pct(st.median(r))} ({pct(min(r))}…{pct(max(r))})")
    print("| " + " | ".join(row) + " |")

def counters(directory):
    values = defaultdict(lambda: defaultdict(list))  # (case, kind) -> (build, event) -> [per unit]
    for path in glob.glob(f"{root}/{directory}/*.txt"):
        parts = os.path.basename(path)[:-4].split("-")
        kind, build, binary, group, n = *parts[:3], *parts[-2:]
        case = "-".join(parts[3:-2])
        output = json.load(open(path[:-4] + ".json"))
        units = output.get("sent") or output["messages"]
        for line in open(path):
            p = line.strip().split(",")
            if len(p) > 2 and p[0].isdigit():
                event = p[2].split(":")[0]
                # Cycles and instructions from every group, pooled.
                values[(case.replace("_", "/"), kind)][(build, event)].append(int(p[0]) / units)
    return values

for directory, builds in (("frontend", ("main", "prefix", "fixed")), ("backend", ("main", "fixed"))):
    values = counters(directory)
    events = sorted({e for v in values.values() for _, e in v}, key=lambda e: (e not in ("cycles", "instructions"), e != "cycles", e))
    print(f"\n## {directory} counters per {'message' if directory == 'frontend' else 'send'}\n")
    print("| case | build kind | build | " + " | ".join(events) + " |\n|" + " --- |" * (len(events) + 3))
    for case, kind in sorted(values):
        v = values[(case, kind)]
        for build in builds:
            print(f"| {case} | {kind} | {build} | " + " | ".join(f"{st.median(v[(build, e)]):.2f}" if (build, e) in v else "" for e in events) + " |")
