#!/usr/bin/env python3
# Profile the pooled proxy for one case with `perf record`, keeping each
# run's instructions per request, so a slow (bimodal) run can be compared with
# a fast one. Usage: profile.py BUILD CASE CONCURRENCY RUNS
import json, os, subprocess, sys, tempfile
sys.argv, args = sys.argv[:1] + ["default", "1"], sys.argv[1:]
HERE = os.path.dirname(os.path.abspath(__file__))
source = open(f"{HERE}/count.py").read().rsplit("\nmain()", 1)[0]
exec(compile(source, "count.py", "exec"))
build, case, concurrency, runs = args[0], args[1], int(args[2]), int(args[3])
identity = tempfile.mkdtemp(dir=HERE)
subprocess.run([DRIVER, "identity", "--identity", identity], check=True)
for index in range(runs):
    suffix = CASES[case]
    server = subprocess.Popen(["taskset", "-c", CPUS["server"], DRIVER, "server", "--identity", identity, *suffix],
                              text=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    data = f"{HERE}/perf-{build}-{case}-{concurrency}-{index}.data"
    try:
        address = ready(server, "server")
        env = dict(os.environ, PROXY_POOL="1")
        proxy = subprocess.Popen(["perf", "record", "-q", "-e", "instructions:u", "-c", "100003", "-o", data,
                                  "taskset", "-c", CPUS["proxy"], BIN[build], "proxy", "--origin", address,
                                  "--concurrency", str(concurrency)],
                                 text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
        address = ready(proxy, "proxy")
        client = subprocess.run(["taskset", "-c", CPUS["client"], DRIVER, "client", "--implementation", "base-open",
                                 "--address", address, "--identity", identity, "--concurrency", str(concurrency),
                                 "--seconds", "3", "--warmup", "1", *suffix], capture_output=True, text=True, timeout=60)
        proxy.stdin.close()
        stdout, _ = proxy.communicate(timeout=30)
        stats = [json.loads(l.removeprefix("STATS ")) for l in stdout.splitlines() if l.startswith("STATS ")][0]
        samples = subprocess.run(["perf", "report", "-i", data, "--stdio", "-q", "--sort", "sym", "--percent-limit", "100"],
                                 capture_output=True, text=True)
        total = subprocess.run(["perf", "report", "-i", data, "--stdio", "--header-only"], capture_output=True, text=True)
        events = [l for l in total.stdout.splitlines() if "sample" in l.lower() and "event count" in l.lower()]
        print(json.dumps({"run": index, "data": data, "requests": stats["requests"], "header": events}), flush=True)
    finally:
        server.terminate()
        server.wait()
