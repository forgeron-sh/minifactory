import os, signal, subprocess, sys
def reset():
    for s in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP, signal.SIGQUIT):
        signal.signal(s, signal.SIG_DFL)
binp, cwd, out, n, rounds = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5]
env = dict(os.environ, ROUNDS=rounds)
procs = [subprocess.Popen([binp, "review_queue_stress", "--ignored", "--nocapture", "--exact", "orchestrate_queue::review_queue_stress"], cwd=cwd, env=env, stdout=subprocess.DEVNULL, stderr=open(f"{out}.{i}", "w"), preexec_fn=reset) for i in range(n)]
for p in procs: p.wait()
print([p.returncode for p in procs])
