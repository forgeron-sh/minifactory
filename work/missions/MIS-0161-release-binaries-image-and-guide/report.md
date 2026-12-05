# MIS-0161 report

## What was built

A release workflow, the files a server needs to run, and the self-hosting guide.

- `.github/workflows/release.yml` builds `minifactory-server` for `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` with `cargo zigbuild` (zig is the C compiler for ring and bundled SQLite, so neither target needs its own gcc), checks that each binary is static, builds a linux/amd64 and linux/arm64 image from those binaries, and on a published release pushes the image to `ghcr.io` and attaches the two tarballs and their checksums. A pull request touching the workflow or `deploy/`, and a manual run, do the same build without pushing or attaching: that is the dry run.
- `deploy/Dockerfile` is a distroless `cc` image holding the binary and the `duckdb` command line (fetched from the PyPI wheel, as CI does), and an empty `/data` owned by the nonroot user. `cc` rather than `static` because DuckDB's binary is dynamic (glibc and libstdc++); the server stays static.
- `deploy/` also holds `minifactory-server.service` (hardened, no secret), a backup service and daily timer, and a Caddyfile.
- `docs/self-hosting.md` takes a human from a VPS to a connected repository. `docs/getting-started.md` points to it and had two mistakes fixed: `token mint` takes `--project`, not `--projects`, and `login` must come before `project add`, which refuses to run without a token.

## Checklist

- Dry run of the workflow: it runs in the pull request's checks; the result is in the PR. Locally I built both targets with the same command: `file` reports `ELF 64-bit LSB executable, x86-64, statically linked` and `ARM aarch64, statically linked`.
- No secret in the image or unit: the Dockerfile copies only the binary, `duckdb` and an empty `/data`; the unit names a data directory and holds no token or key. Docker is not available in this session, so the image itself was not built or listed. That is the one item not shown here; the workflow's image job builds it on the PR.
- The guide followed: with the static x86_64 binary, `init`, `project create`, `token mint`, `serve` (`/health` answered `ok`) and `backup` ran as written. Then, with the CLI and `MINIFACTORY_TOKEN` (the sandbox has no keyring, so `login` itself failed with "cannot reach the credential store"), `project add` printed `project http://127.0.0.1:8080/p/demo` and `init` created `DRV-0001`. This found the login-before-add order. Not run: a fresh VPS, systemd units, Caddy, TLS, the container commands.
- Gates: only `cargo build` of the CLI and server was run. No Rust source changed. Per the project's method, fmt, clippy and the suite are left to CI.

## Choices

The base is `distroless/cc-debian12:nonroot`. The container uses `--network host` in the guide, because plain HTTP is refused off loopback and the default listens on `127.0.0.1`. The image takes the binaries the workflow already built instead of compiling again.
