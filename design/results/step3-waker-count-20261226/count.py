#!/usr/bin/env python3
# Count the proxy's user instructions per forwarded request, for the waker
# fix's pair: base-http main on base-buffer 0.4.0 against main on 0.4.1, both
# on base-scheduler 0.8.0, with pooled storage (PROXY_POOL=1). The server and
# client are main040's binary for both, so only the proxy differs. Each run
# counts the proxy's whole life under `perf stat`, divided by the requests
# its STATS line reports, warmup included.
import json, os, subprocess, sys, selectors, tempfile, itertools

HERE = os.path.dirname(os.path.abspath(__file__))
BUILD = sys.argv[1] if len(sys.argv) > 1 else "default"
REPEATS = int(sys.argv[2]) if len(sys.argv) > 2 else 3
SUFFIX = "" if BUILD == "default" else "-jcc"
BIN = {n: f"{HERE}/target-{n}{SUFFIX}/release/base-http-client-benchmark" for n in ("main040", "main041")}
DRIVER = BIN["main040"]
CASES = {
    "hello": [],
    "response-1048576": ["--payload", "1048576"],
    "upload-1048576": ["--upload", "1048576"],
    "upload-chunked-1048576": ["--upload", "1048576", "--chunked"],
    "both-65536": ["--upload", "65536", "--payload", "65536"],
}
POOLED = os.environ.get("STORAGE", "pooled") == "pooled"
ONLY = sys.argv[3] if len(sys.argv) > 3 else None
CPUS = {"client": "1", "proxy": "2", "server": "3,7"}


def ready(process, what):
    selector = selectors.DefaultSelector()
    selector.register(process.stdout, selectors.EVENT_READ)
    if not selector.select(timeout=10):
        raise RuntimeError(f"{what} did not become ready")
    line = process.stdout.readline().strip()
    if not line.startswith("READY "):
        raise RuntimeError(f"invalid {what} startup: {line!r}")
    return line.removeprefix("READY ")


def run(build, case, concurrency, identity):
    suffix = CASES[case]
    server = subprocess.Popen(["taskset", "-c", CPUS["server"], DRIVER, "server", "--identity", identity, *suffix],
                              text=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    stat = tempfile.NamedTemporaryFile(dir=HERE, suffix=".stat", delete=False).name
    try:
        address = ready(server, "server")
        env = dict(os.environ)
        if POOLED:
            env["PROXY_POOL"] = "1"
        proxy = subprocess.Popen(["perf", "stat", "-x,", "-e", "instructions:u,cycles:u", "-o", stat,
                                  "taskset", "-c", CPUS["proxy"], BIN[build], "proxy", "--origin", address,
                                  "--concurrency", str(concurrency)],
                                 text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
        address = ready(proxy, "proxy")
        client = subprocess.run(["taskset", "-c", CPUS["client"], DRIVER, "client", "--implementation", "base-open",
                                 "--address", address, "--identity", identity, "--concurrency", str(concurrency),
                                 "--seconds", "3", "--warmup", "1", *suffix], capture_output=True, text=True, timeout=60)
        if client.returncode:
            raise RuntimeError(client.stderr)
        measured = json.loads(client.stdout)
        proxy.stdin.close()
        stdout, stderr = proxy.communicate(timeout=20)
        stats = [json.loads(l.removeprefix("STATS ")) for l in stdout.splitlines() if l.startswith("STATS ")][0]
        if stats["failures"] or stats["requests"] != measured["requests"] + measured["warmup_requests"]:
            raise RuntimeError(f"proxy accounting: {stats} {measured}")
        counts = {}
        for line in open(stat):
            fields = line.strip().split(",")
            if len(fields) > 2 and fields[0].isdigit():
                counts[fields[2]] = int(fields[0])
        return stats["requests"], counts["instructions:u"] / stats["requests"], counts["cycles:u"] / stats["requests"]
    finally:
        server.terminate()
        server.wait()
        os.unlink(stat)


def main():
    identity = tempfile.mkdtemp(dir=HERE)
    subprocess.run([DRIVER, "identity", "--identity", identity], check=True)
    out = open(f"{HERE}/counts-{BUILD}{'' if POOLED else '-heap'}.jsonl", "a")
    for repeat in range(REPEATS):
        order = ("main040", "main041") if repeat % 2 == 0 else ("main041", "main040")
        for case, concurrency in itertools.product(CASES, (1, 32)):
            if ONLY and f"{case}/{concurrency}" != ONLY:
                continue
            for build in order:
                requests, instructions, cycles = run(build, case, concurrency, identity)
                row = {"build_kind": BUILD, "build": build, "case": case, "concurrency": concurrency,
                       "repeat": repeat, "storage": "pooled" if POOLED else "heap", "requests": requests, "instructions_u": round(instructions, 1),
                       "cycles_u": round(cycles, 1)}
                print(json.dumps(row), file=out, flush=True)
                print(json.dumps(row), flush=True)


main()
