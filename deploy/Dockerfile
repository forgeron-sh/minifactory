# The server's image. It is built from the static binaries the release workflow already
# compiled (dist/minifactory-server-<arch>), so the image holds the binary, the `duckdb`
# command line the warehouse runs, and nothing else: no token, no key, no data.
# Build context: the repository root, with dist/ filled by the workflow.

# DuckDB's own build of its command line, from the wheel PyPI serves (as CI does).
FROM python:3.13-slim AS duckdb
ARG TARGETARCH
RUN case "$TARGETARCH" in \
      amd64) platform=manylinux2014_x86_64 ;; \
      arm64) platform=manylinux2014_aarch64 ;; \
      *) echo "unsupported architecture: $TARGETARCH" >&2; exit 1 ;; \
    esac \
 && pip download --quiet --no-deps --only-binary=:all: --platform "$platform" \
      duckdb-cli==2.0.1 -d /wheel \
 && python3 -m zipfile -e /wheel/duckdb_cli-*.whl /unpacked \
 && install -m 0755 /unpacked/duckdb_cli/duckdb /duckdb \
 && mkdir /data

# The DuckDB binary is dynamic (glibc, libstdc++); the server is static. distroless/cc
# has exactly those libraries and no shell.
FROM gcr.io/distroless/cc-debian12:nonroot
ARG TARGETARCH
COPY --from=duckdb /duckdb /usr/local/bin/duckdb
# An empty directory the nonroot user owns, so a fresh named volume mounted on it is
# writable and `init /data` accepts it.
COPY --from=duckdb --chown=65532:65532 /data /data
COPY --chmod=0755 dist/minifactory-server-${TARGETARCH} /usr/local/bin/minifactory-server
# The data directory is a volume, filled by `init` at run time: never part of the image.
VOLUME /data
WORKDIR /data
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/minifactory-server", "--data", "/data"]
CMD ["serve"]
