#!/usr/bin/env bash
# issue-0048 隔離檢查（拋棄式容器、無網路、合成資料，不碰任何正式部署）。
#
# 用法：docs/issues/issue-0048/probe.sh IMAGE [BIN_DIR]
#   IMAGE：Wukong 映像。
#   BIN_DIR：放有待驗版本 wukong、wukong-schedulerd 的目錄（要能在映像的系統上執行）；
#            省略時驗映像內建的版本。
set -euo pipefail

image="${1:?usage: probe.sh IMAGE [BIN_DIR]}"
bin="${2:-}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

args=(--rm --network none -e USER_ID="$(id -u)" -e GROUP_ID="$(id -g)"
    -v "$here/probe.py":/probe/probe.py:ro)
if [[ -n "$bin" ]]; then
    bin="$(cd "$bin" && pwd)"
    for name in wukong wukong-schedulerd; do
        args+=(-v "$bin/$name":/usr/local/bin/"$name":ro)
    done
fi

docker run "${args[@]}" --entrypoint bash "$image" \
    /usr/local/bin/docker-entrypoint.sh python3 -I /probe/probe.py
