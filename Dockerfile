# syntax=docker/dockerfile:1
# ── Build stage: download release binaries ──
# VERSION is the wukong release tag to pull binaries from. The release workflow
# rewrites this default for the packaged docker bundle; for a local `docker
# build` pass --build-arg VERSION=vX.Y.Z to select a specific release.
ARG VERSION=v0.17.1
ARG TARGET=x86_64-unknown-linux-musl
ARG REPO=raybird/Wukong
# Node comes from the official image, not from apt (bookworm ships 18; the Memoria
# overlay needs 22.16+, issue-0051). Keep this default equal to NODE_IMAGE in
# release/runtime-inputs.env — scripts/test-docker-runtime.sh checks it.
ARG NODE_IMAGE=node:24-bookworm-slim@sha256:f3690d9da7fcdea20facb2f14f08cbd0f6e442164d8b4bae44f11e850597b48f
FROM ${NODE_IMAGE} AS node

FROM debian:bookworm-slim AS downloader

ARG VERSION
ARG TARGET
ARG REPO

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl tar && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /bins

RUN set -eux; \
    base_url="https://github.com/${REPO}/releases/download/${VERSION}"; \
    for bin in wukong wukong-telegram wukong-web wukong-schedulerd; do \
      tarball="${bin}-${TARGET}.tar.gz"; \
      curl -fsSL "${base_url}/${tarball}" -o "/tmp/${tarball}"; \
      tar -xzf "/tmp/${tarball}" -C /bins "${bin}"; \
      chmod +x "/bins/${bin}"; \
      rm -f "/tmp/${tarball}"; \
    done

# ── Runtime stage ──
FROM debian:bookworm-slim

# OPENCODE_VERSION pins OpenCode V2 (@opencode/cli). Wukong speaks the V2 protocol
# only, so this stays on the version release/runtime-inputs.env pins (issue-0044);
# pass --build-arg OPENCODE_VERSION=X.Y.Z only to try another 2.x release.
ARG OPENCODE_VERSION=2.3.2

COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules/npm /usr/local/lib/node_modules/npm
COPY --from=node /usr/local/include/node /usr/local/include/node
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm && \
    ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

# Install runtime deps + gosu + opencode npm package (pinned via OPENCODE_VERSION)
# tzdata is required for TZ to resolve: without it the container silently stays on
# UTC, which would put the opencode idle-restart window (a local-time range) hours
# away from where the operator thinks it is.
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl git gh gosu python3 python3-pip pipx ripgrep fzf tzdata && \
    npm install -g "@opencode/cli@${OPENCODE_VERSION}" && \
    opencode --version && \
    rm -rf /var/lib/apt/lists/* /root/.npm

# Copy wukong binaries from downloader stage
COPY --from=downloader /bins/wukong /usr/local/bin/wukong
COPY --from=downloader /bins/wukong-telegram /usr/local/bin/wukong-telegram
COPY --from=downloader /bins/wukong-web /usr/local/bin/wukong-web
COPY --from=downloader /bins/wukong-schedulerd /usr/local/bin/wukong-schedulerd

# Create non-root user (UID/GID will be remapped at runtime via entrypoint)
RUN useradd -m -s /bin/bash wukong

ENV HOME=/home/wukong
ENV PIPX_HOME=/home/wukong/.local/pipx
ENV PIPX_BIN_DIR=/home/wukong/.local/bin
ENV PATH="/home/wukong/.local/bin:/usr/local/bin:${PATH}"

# Preinstall Agent Reach CLI only; user-specific channel setup runs interactively.
RUN mkdir -p "$PIPX_HOME" "$PIPX_BIN_DIR" && \
    chown -R wukong:wukong /home/wukong/.local && \
    gosu wukong pipx install https://github.com/Panniantong/agent-reach/archive/main.zip && \
    gosu wukong agent-reach --help >/dev/null

# Copy default workspace templates (SOUL.md, AGENTS.md)
RUN mkdir -p /usr/local/share/wukong
COPY workspace/SOUL.md workspace/AGENTS.md /usr/local/share/wukong/

# Prepare directories and entrypoint
COPY scripts/docker-entrypoint.sh /usr/local/bin/docker-entrypoint.sh
COPY scripts/opencode-idle-restart.sh /usr/local/bin/opencode-idle-restart.sh
RUN chmod +x /usr/local/bin/docker-entrypoint.sh /usr/local/bin/opencode-idle-restart.sh

# Default environment
ENV WUKONG_WORKSPACE=/workspace

WORKDIR /workspace
ENTRYPOINT ["/usr/local/bin/docker-entrypoint.sh"]
