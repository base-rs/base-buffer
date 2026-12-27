#!/usr/bin/env python3
# Round 3's gate: cg1 and cg1-aligned counts (candidate median at or below
# main's maximum) and the client path's ranges (overlap).
# Usage: tables3.py DIR, DIR holding cg1.jsonl, cg1-aligned.jsonl and client/*.log
# (in this repository, the directory beside this script).
import collections, glob, json, re, statistics as st, sys
R = sys.argv[1]
out = []
fails = []
def cell(v): return f"{st.median(v):,.1f} ({min(v):,.1f}–{max(v):,.1f})"
for kind in ("cg1", "cg1-aligned"):
    d = collections.defaultdict(list)
    for l in open(f"{R}/{kind}.jsonl"):
        r = json.loads(l); d[(r["workload"], r["case"], r["build"])].append(r["instructions_u"])
    cases = sorted({(w, c) for w, c, _ in d}, key=lambda x: (["hello", "client", "proxy"].index(x[0]), x[1]))
    out += [f"## Instructions a request, {kind} (5 repeats a build)", "",
            "| workload | case | main | candidate | difference | at or below main's spread |", "| --- | --- | --- | --- | --- | --- |"]
    n = 0
    for w, c in cases:
        m, s = d[(w, c, "main")], d[(w, c, "simplify")]
        diff = st.median(s) - st.median(m); ok = st.median(s) <= max(m); n += ok
        if not ok: fails.append(f"{kind} {w} {c} {diff:+,.1f} (candidate {st.median(s):,.1f}, main max {max(m):,.1f})")
        out.append(f"| {w} | {c} | {cell(m)} | {cell(s)} | {diff:+,.1f} ({diff/st.median(m):+.2%}) | {'yes' if ok else '**no**'} |")
    out += ["", f"{n} of {len(cases)} at or below main's spread.", ""]
out += ["## Client path: base-open, TCP, 32 connections (10 invocations a build, alternating)", "",
        "| build | metric | main | candidate | difference of medians | ranges |", "| --- | --- | --- | --- | --- | --- |"]
for kind in ("default", "aligned"):
    v = {}
    for b in ("main", "simplify"):
        rs, cpu = [], []
        for f in glob.glob(f"{R}/client/{kind}-{b}-*.log"):
            m = re.search(r"(\d+) req/s, ([\d.]+) CPU us/req", open(f).read()); rs.append(float(m[1])); cpu.append(float(m[2]))
        assert len(rs) == 10, (kind, b, len(rs))
        v[b] = (rs, cpu)
    for i, name in ((0, "req/s"), (1, "CPU µs/req")):
        m, s = v["main"][i], v["simplify"][i]
        ov = max(min(m), min(s)) <= min(max(m), max(s))
        better = (st.median(s) > st.median(m)) if i == 0 else (st.median(s) < st.median(m))
        if not ov: fails.append(f"client {kind} {name} apart, {'better' if better else 'worse'}")
        out.append(f"| {kind} | {name} | {cell(m)} | {cell(s)} | {st.median(s)/st.median(m)-1:+.1%} | {'overlap' if ov else ('apart, better' if better else '**apart, worse**')} |")
out += ["", "Misses: " + ("none" if not fails else "; ".join(fails))]
print("\n".join(out))
