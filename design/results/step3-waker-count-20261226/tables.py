#!/usr/bin/env python3
# Make table.md from the counts in results/: medians and ranges of the
# proxy's user instructions a request, per case, for each build.
import collections, json, os, statistics as st

HERE = os.path.dirname(os.path.abspath(__file__))
def rows(name):
    return [json.loads(l) for l in open(f"{HERE}/results/{name}")]
pooled = rows("round1.jsonl") + rows("response-1048576-1-pooled.jsonl")
heap = rows("response-1048576-1-heap.jsonl")
def line(label, a, b):
    return (f"| {label} | {len(a)} + {len(b)} | {st.median(a):,.0f} ({min(a):,.0f}–{max(a):,.0f}) | "
            f"{st.median(b):,.0f} ({min(b):,.0f}–{max(b):,.0f}) | {st.median(b)-st.median(a):+,.0f} "
            f"({100*(st.median(b)/st.median(a)-1):+.2f}%) |")
out = ["| Case | Runs | 0.4.0 median (range) | 0.4.1 median (range) | 0.4.1 − 0.4.0 |", "|---|---|---|---|---|"]
d = collections.defaultdict(list)
for r in pooled:
    d[(r["case"], r["concurrency"], r["build"])].append(r["instructions_u"])
for case in ["hello", "response-1048576", "upload-1048576", "upload-chunked-1048576", "both-65536"]:
    for c in (1, 32):
        out.append(line(f"{case} / {c}", d[(case, c, "main040")], d[(case, c, "main041")]))
h = collections.defaultdict(list)
for r in heap:
    h[r["build"]].append(r["instructions_u"])
out.append(line("response-1048576 / 1, heap", h["main040"], h["main041"]))
open(f"{HERE}/table.md", "w").write("\n".join(out) + "\n")
