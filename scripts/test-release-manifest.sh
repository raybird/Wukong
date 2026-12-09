#!/usr/bin/env bash
set -euo pipefail

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
checksum_script="$(pwd)/scripts/generate-sha256sums.sh"

runtime_inputs='{"AGENT_REACH_ARCHIVE_SHA256":"0123456789012345678901234567890123456789012345678901234567890123","AGENT_REACH_REF":"0123456789012345678901234567890123456789","BASE_IMAGE":"debian:bookworm-slim@sha256:0123456789012345678901234567890123456789012345678901234567890123","DEBIAN_SNAPSHOT":"20260712T000000Z","NODE_IMAGE":"node:24-bookworm-slim@sha256:0123456789012345678901234567890123456789012345678901234567890123","OPENCODE_INTEGRITY":"sha512-example","OPENCODE_VERSION":"1.2.3"}'
compatibility='{"affectedState":[],"backupRequired":false,"instructionsUrl":null,"irreversibleMigration":false,"rollbackSafeTo":"v0.17.1","schemaVersion":1}'
printf '%s\n' "$compatibility" > "$tmp/data-compatibility.json"
scripts/generate-release-manifest.sh --tag v0.18.0-rc.1 --commit 0123456789012345678901234567890123456789 --channel rc --image-reference ghcr.io/raybird/wukong:v0.18.0-rc.1 --image-digest sha256:0123456789012345678901234567890123456789012345678901234567890123 --platform linux/amd64 --runtime-inputs "$runtime_inputs" --data-compatibility "$tmp/data-compatibility.json" --output "$tmp/release-manifest.json"
python3 -c 'import json,sys; data=json.load(open(sys.argv[1])); assert data["productTag"] == "v0.18.0-rc.1"; assert data["promotedFrom"] is None; assert data["runtimeInputs"]["BASE_IMAGE"].startswith("debian:"); assert data["runtimeInputs"]["NODE_IMAGE"].startswith("node:24-bookworm-slim@sha256:"); assert data["dataCompatibility"]["rollbackSafeTo"] == "v0.17.1"' "$tmp/release-manifest.json"
scripts/generate-release-manifest.sh --tag v0.18.0 --commit 0123456789012345678901234567890123456789 --channel stable --image-reference ghcr.io/raybird/wukong:v0.18.0 --image-digest sha256:0123456789012345678901234567890123456789012345678901234567890123 --platform linux/amd64 --runtime-inputs "$runtime_inputs" --data-compatibility "$tmp/data-compatibility.json" --output "$tmp/stable-manifest.json"
python3 -c 'import json,sys; data=json.load(open(sys.argv[1])); assert data["channel"] == "stable"; assert data["promotedFrom"] is None; assert data["image"]["buildOriginTag"] == "v0.18.0"' "$tmp/stable-manifest.json"
if scripts/generate-release-manifest.sh --tag v0.18.0 --commit 0123456789012345678901234567890123456789 --channel stable --image-reference ghcr.io/raybird/wukong:v0.18.0 --image-digest sha256:0123456789012345678901234567890123456789012345678901234567890123 --platform linux/amd64 --runtime-inputs '{}' --output "$tmp/invalid.json"; then
    echo "manifest accepted incomplete runtime inputs" >&2
    exit 1
fi
floating_node="${runtime_inputs/node:24-bookworm-slim@sha256:0123456789012345678901234567890123456789012345678901234567890123/node:24-bookworm-slim}"
if scripts/generate-release-manifest.sh --tag v0.18.0 --commit 0123456789012345678901234567890123456789 --channel stable --image-reference ghcr.io/raybird/wukong:v0.18.0 --image-digest sha256:0123456789012345678901234567890123456789012345678901234567890123 --platform linux/amd64 --runtime-inputs "$floating_node" --data-compatibility "$tmp/data-compatibility.json" --output "$tmp/invalid.json" 2>/dev/null; then
    echo "manifest accepted a NODE_IMAGE without a digest" >&2
    exit 1
fi

printf 'one\n' > "$tmp/one"
printf 'two\n' > "$tmp/two"
scripts/generate-sha256sums.sh "$tmp"
grep -Fq 'one' "$tmp/SHA256SUMS"
grep -Fq 'two' "$tmp/SHA256SUMS"
! grep -Fq 'SHA256SUMS' "$tmp/SHA256SUMS"

mkdir "$tmp/relative"
printf 'relative\n' > "$tmp/relative/artifact"
(cd "$tmp" && "$checksum_script" relative)
grep -Fq 'artifact' "$tmp/relative/SHA256SUMS"

echo "release manifest checks passed"
