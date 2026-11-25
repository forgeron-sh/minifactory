#!/bin/sh
# Usage: slow_authority.sh <minifactory binary> <push delay seconds> <run args...>
set -e
MF=$1; DELAY=$2; shift 2
W=$(mktemp -d); cd "$W"; mkdir repo out xdg home; cd repo; git init -q
export HOME="$W/home" XDG_CONFIG_HOME="$W/xdg"; unset MINIFACTORY_ROLE
mkdir -p "$W/xdg/minifactory"
cat > "$W/agent.sh" <<'A'
#!/bin/sh
printf 'agent started session=%s\n' "$MINIFACTORY_SESSION"
sleep "${AGENT_SLEEP:-2}"
printf 'agent done\n'
exit 5
A
printf 'command = ["/bin/sh", "%s"]\nprompt = "p {mission}"\nheartbeat_seconds = 1\n' "$W/agent.sh" > "$W/xdg/minifactory/agent.toml"
cat > "$W/plan.toml" <<'P'
title = "Ready"
body = """
## Objective

Ready.
"""
decided = []

[[milestones]]
position = 1
title = "First"
body = "The first milestone."
P
"$MF" mission new --from "$W/plan.toml" >/dev/null
"$MF" mission ready MIS-0001 >/dev/null
# An ssh authority whose host does not answer for DELAY seconds, then fails: an
# offline laptop with a firewalled ssh remote.
git remote add origin "ssh://unreachable.invalid/repo.git"
git config core.sshCommand "sleep $DELAY; false"
"$MF" init --authority origin >/dev/null
start=$(date +%s)
set +e
"$MF" "$@"
code=$?
end=$(date +%s)
echo "exit=$code elapsed=$((end-start))s"
"$MF" list sessions 2>&1 | head -3
