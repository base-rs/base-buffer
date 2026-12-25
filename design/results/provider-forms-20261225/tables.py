#!/usr/bin/env python3
# The provider forms' round: per case and build, ns per operation (micro) or
# per unit (bodies), median [min–max] over five runs, each variant against
# main, "apart" when the ranges do not overlap; and instructions per operation
# or unit, counted once. Usage: tables.py RESULTS
import collections, glob, json, os, re, statistics, sys

d = sys.argv[1]
builds = ["main", "concrete", "inline", "generic"]
med = statistics.median
cell = lambda v: f"{med(v):.2f} [{min(v):.2f}–{max(v):.2f}]" if med(v) < 1000 else f"{med(v):,.0f} [{min(v):,.0f}–{max(v):,.0f}]"


def vs(a, b):
    tag = "faster" if max(a) < min(b) else "SLOWER" if min(a) > max(b) else "overlap"
    return f"{(med(a) / med(b) - 1) * 100:+.1f}% {tag}"


def counter(path, event):
    for line in open(path):
        p = line.strip().split(",")
        if len(p) > 2 and p[2].startswith(event) and p[0][:1].isdigit():
            return float(p[0])


times = collections.defaultdict(list)
for kind in ["micro", "bodies"]:
    for path in glob.glob(os.path.join(d, kind, "*.jsonl")):
        build_kind, build, _ = os.path.basename(path)[:-6].split("-")
        for line in open(path):
            if line.startswith("{"):
                r = json.loads(line)
                key = r["case"] if kind == "micro" else f"{r['case']}/{r['size']}"
                times[(kind, build_kind, key, build)].append(r["ns_per_op"] if kind == "micro" else r["ns_per_unit"])

counts = {}
for path in glob.glob(os.path.join(d, "counts", "micro-*-1000000.txt")):
    _, build_kind, build, case, _ = os.path.basename(path)[:-4].split("-", 4)
    other = path.replace("-1000000.txt", "-3000000.txt")
    counts[("micro", build_kind, case, build)] = (counter(other, "instructions") - counter(path, "instructions")) / 2e6
for path in glob.glob(os.path.join(d, "counts", "bodies-*.txt")):
    _, build_kind, build, rest = os.path.basename(path)[:-4].split("-", 3)
    name, size = rest.rsplit("-", 1)
    row = [json.loads(l) for l in open(path[:-4] + ".jsonl") if l.startswith("{")][0]
    counts[("bodies", build_kind, f"{name}/{size}", build)] = counter(path, "instructions") / row["units"]

for kind, unit in [("micro", "ns per operation"), ("bodies", "ns per unit")]:
    for build_kind in ["aligned", "default"]:
        cases = sorted({k[2] for k in times if k[:2] == (kind, build_kind)})
        print(f"\n### {kind}, {build_kind}, {unit}\n")
        print("| case | " + " | ".join(builds) + " | concrete vs main | inline vs main | generic vs main | inline vs concrete | inline vs generic |")
        print("|" + " --- |" * 10)
        for case in cases:
            g = lambda b: times[(kind, build_kind, case, b)]
            print(f"| {case} | " + " | ".join(cell(g(b)) for b in builds)
                  + f" | {vs(g('concrete'), g('main'))} | {vs(g('inline'), g('main'))} | {vs(g('generic'), g('main'))} | {vs(g('inline'), g('concrete'))} | {vs(g('inline'), g('generic'))} |")
        print(f"\nInstructions per {'operation' if kind == 'micro' else 'unit'}, counted once:\n")
        print("| case | " + " | ".join(builds) + " |")
        print("|" + " --- |" * 5)
        for case in cases:
            c = [counts.get((kind, build_kind, case, b)) for b in builds]
            print(f"| {case} | " + " | ".join("—" if x is None else (f"{x:.1f}" if x < 10000 else f"{x:,.0f}") for x in c) + " |")
