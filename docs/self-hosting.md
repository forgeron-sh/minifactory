# Self-hosting a Minifactory server

A project lives on a Minifactory server (DEC-0109): its records, drives and logs. Git keeps only the code. This guide takes you from a fresh Linux VPS to a repository whose CLI has added a project of that server. For one person on one machine, the loopback setup in [getting-started.md](getting-started.md) is enough.

You need a VPS with a public address, a host name pointing at it (`factory.example.com` below), and ports 80 and 443 open. Commands run as root unless said otherwise.

## 1. Get the server

Each release attaches `minifactory-server-x86_64-unknown-linux-musl.tar.gz` and `minifactory-server-aarch64-unknown-linux-musl.tar.gz` (static, no libraries needed), with a `.sha256` each, and publishes a container image, `ghcr.io/forgeron-sh/minifactory-server`, for linux/amd64 and linux/arm64. Use the binary or the image.

### With the binary

```sh
arch=$(uname -m)   # x86_64 or aarch64
base=https://github.com/forgeron-sh/minifactory/releases/latest/download
curl -fLO "$base/minifactory-server-$arch-unknown-linux-musl.tar.gz"
curl -fLO "$base/minifactory-server-$arch-unknown-linux-musl.tar.gz.sha256"
sha256sum -c minifactory-server-$arch-unknown-linux-musl.tar.gz.sha256
tar -xzf minifactory-server-$arch-unknown-linux-musl.tar.gz -C /usr/local/bin
```

The event warehouse (DEC-0106) runs the DuckDB command line, which the server finds on `PATH`. Install it next to the server from [duckdb.org](https://duckdb.org/docs/installation) (`duckdb` in `/usr/local/bin`). The image already holds it.

Create a user and an empty data directory, run `init` in it, and keep the owner token it prints. It is shown once, and it is the key to every project:

```sh
useradd --system --home-dir /var/lib/minifactory --shell /usr/sbin/nologin minifactory
install -d -o minifactory -g minifactory /var/lib/minifactory
sudo -u minifactory minifactory-server init /var/lib/minifactory   # prints the owner token
```

If you lose it, `minifactory-server --data /var/lib/minifactory owner reset` revokes it and prints a new one. Run it as `minifactory`, so the files stay owned by that user.

Install the unit from `deploy/` of this repository and start it:

```sh
install -m 0644 deploy/minifactory-server.service /etc/systemd/system/
systemctl daemon-reload
systemctl enable --now minifactory-server
journalctl -u minifactory-server -n 5     # serving /var/lib/minifactory on http://127.0.0.1:8080
```

### With the image

```sh
docker volume create minifactory
docker run --rm -v minifactory:/data ghcr.io/forgeron-sh/minifactory-server init /data   # prints the owner token
docker run -d --name minifactory --restart unless-stopped --network host \
  -v minifactory:/data ghcr.io/forgeron-sh/minifactory-server
```

`--network host` is what lets the container listen on the host's loopback, where the proxy of the next step reaches it. The image holds the binary and DuckDB; the token, the configuration and the data are in the volume. Later `minifactory-server` commands are `docker exec minifactory minifactory-server --data /data <command>`.

## 2. TLS

Tokens travel in every request, so the server refuses plain HTTP on any address but loopback (DEC-0104). Two ways to give it TLS.

**Caddy in front (recommended).** The server keeps its default `listen = "127.0.0.1:8080"` and Caddy gets and renews the certificate. Install Caddy, put `deploy/Caddyfile` in `/etc/caddy/Caddyfile` with your host name, and `systemctl reload caddy`.

**The server itself.** Put a certificate and its key in the data directory and uncomment `[tls]` in `server.toml`, with `listen = "0.0.0.0:443"`:

```toml
listen = "0.0.0.0:443"

[tls]
cert = "cert.pem"
key = "key.pem"
```

Keep `key.pem` readable by the `minifactory` user only, and restart the service. The unit does not give the server the right to bind a port below 1024: add `AmbientCapabilities=CAP_NET_BIND_SERVICE` to it for port 443, or keep Caddy.

Check from your own machine: `curl https://factory.example.com/health`.

## 3. Backups

`minifactory-server backup <dir>` copies every project of the data directory into an empty directory while the server runs, and the copy stands alone: restoring is copying it back over an empty data directory (service stopped), then starting the service. The units in `deploy/` take one copy a day in its own dated directory:

```sh
install -d -o minifactory -g minifactory /var/backups/minifactory
install -m 0644 deploy/minifactory-backup.service deploy/minifactory-backup.timer /etc/systemd/system/
systemctl daemon-reload
systemctl enable --now minifactory-backup.timer
systemctl start minifactory-backup.service   # one now, to see it work
ls /var/backups/minifactory
```

The directories pile up: delete old ones, and copy the newest off the machine (`rsync`, `restic`, your provider's snapshots). A backup on the same disk is not a backup. The backup holds `server.toml` and the projects, tokens included, so protect it like the data directory.

## 4. A project and a token

On the server, as the `minifactory` user:

```sh
minifactory-server --data /var/lib/minifactory project create demo
minifactory-server --data /var/lib/minifactory token mint --kind human --name me --project demo
```

`project create` takes `--repository owner/name` for a project whose code is on GitHub and whose changes the server opens (it then needs the `[github]` table of `server.toml`). `token mint` prints the token once; mint one per person and one `--kind runner` per machine that runs agents, each limited to the projects it names. `token revoke <id>` takes one back.

## 5. Connect a repository

On your own machine, with the CLI installed (`cargo install --path crates/minifactory-cli` from a clone of this repository) and a git repository with at least one commit:

```sh
cd my-project
echo "$TOKEN" | minifactory login https://factory.example.com
minifactory project add https://factory.example.com/p/demo
minifactory init
```

`login` comes first because `project add` talks to the server with your token: it reads the token on stdin, checks it against the server and keeps it in the system keyring. Without a keyring (a headless machine, a CI job), `export MINIFACTORY_TOKEN=...` instead, which wins over the stored token and is how an agent session is given its own. `project add` then checks `/health` and the protocol version before it writes anything. A command that cannot reach the server fails with one line that names the address.

## What the server keeps

Everything is under the data directory: `server.toml`, `server.sqlite` (tokens, as hashes only, and the project list) and `projects/<slug>/` (the project's SQLite database, drive files and logs). Nothing about a project is anywhere else, so the backup of that one directory is the whole state.
