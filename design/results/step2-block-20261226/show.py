import collections, sys
d = collections.defaultdict(dict); order = []
for l in open(sys.argv[1]):
    k, f, c, v, x = l.split(); d[(f, c, k)][v] = float(x)
    if v not in order: order.append(v)
print("family case kind main " + " ".join(order[1:]) + " (vs main)")
for key in sorted(d):
    r = d[key]; m = r["main"]
    print(f"{key[0]:7} {key[1]:18} {key[2]:7} {m:8.2f} " + " ".join(f"{r[v]-m:+7.2f}" if v in r else "     -" for v in order[1:]))
