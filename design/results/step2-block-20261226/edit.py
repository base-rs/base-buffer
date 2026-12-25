import sys
p, *sigs = sys.argv[1:]
s = open(p).read()
for sig in sigs:
    a = "    #[inline]\n" + sig
    assert s.count(a) == 1, sig
    s = s.replace(a, sig)
open(p, 'w').write(s)
