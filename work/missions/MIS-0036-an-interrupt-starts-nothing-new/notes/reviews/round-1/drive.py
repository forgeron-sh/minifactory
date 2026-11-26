import signal, subprocess, sys
def reset():
    for s in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP, signal.SIGQUIT):
        signal.signal(s, signal.SIG_DFL)
binp, cwd, out, n, name = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5]
procs = [subprocess.Popen([binp, "--ignored", "--nocapture", "--exact", name], cwd=cwd, stdout=subprocess.DEVNULL, stderr=open(f"{out}.{i}", "w"), preexec_fn=reset) for i in range(n)]
for p in procs: p.wait()
