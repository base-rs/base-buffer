import sys
p, names = sys.argv[1], sys.argv[2:]
s = open(p).read()
for n in names:
    for sig in (f"    #[inline]\n    fn {n}(", f"    #[inline]\n    pub fn {n}("):
        if s.count(sig) == 1:
            s = s.replace(sig, sig.replace("    #[inline]\n", "")); break
    else:
        sys.exit(f"not found once: {n}")
open(p, 'w').write(s)
