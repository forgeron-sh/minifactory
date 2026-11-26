import signal, subprocess, sys
def reset():
    for s in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP, signal.SIGQUIT):
        signal.signal(s, signal.SIG_DFL)
binp, cwd, out, n = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
procs = [subprocess.Popen([binp, "review3_stress", "--ignored", "--nocapture", "--exact", "orchestrate::review3_stress"], cwd=cwd, stdout=subprocess.DEVNULL, stderr=open(f"{out}.{i}", "w"), preexec_fn=reset) for i in range(n)]
for p in procs: p.wait()
