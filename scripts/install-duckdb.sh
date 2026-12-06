#!/usr/bin/env bash
# Installs the DuckDB command line the event warehouse shells out to (MIS-0125: the
# bundled library took 16 minutes to build). The PyPI wheel is DuckDB's own build;
# it is downloaded and unzipped, never pip-installed, so no Python environment is
# touched and it works where GitHub release downloads are blocked.
# Usage: scripts/install-duckdb.sh [dest_dir]   (default: ~/.local/bin, put it on PATH)
set -euo pipefail

version="2.0.1"
dest="${1:-$HOME/.local/bin}"

if command -v duckdb >/dev/null 2>&1 && duckdb --version | grep -q "v$version"; then
  echo "duckdb $version already on PATH"
  exit 0
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
python3 -m pip download --quiet --no-deps --only-binary=:all: "duckdb-cli==$version" -d "$work"
python3 -I -c 'import sys, zipfile, glob; zipfile.ZipFile(glob.glob(sys.argv[1] + "/duckdb_cli-*.whl")[0]).extractall(sys.argv[1] + "/wheel")' "$work"
mkdir -p "$dest"
install -m 755 "$work/wheel/duckdb_cli/duckdb" "$dest/duckdb"
"$dest/duckdb" --version
case ":$PATH:" in *":$dest:"*) ;; *) echo "add $dest to PATH" ;; esac
