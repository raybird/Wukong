#!/usr/bin/env bash
# End-to-end check for the optional Memoria runtime overlay.
#
# The pairing this guards: the runtime is built on one Node and loaded by the Node
# inside the *Wukong* image. Memoria 1.x bundled better-sqlite3 as an ABI-specific
# prebuild, so a mismatch surfaced as NODE_MODULE_VERSION at the moment the agent
# shelled out, exactly where nobody is looking. Memoria 2.x uses node:sqlite and its
# helper's native modules (@libsql/client, onnxruntime-node) are N-API, which was
# measured to survive a Node change (review-fdb04bf S-1); only the matching pair
# is verified, and this script is that verification.
#
# So this does not compare version strings. It publishes the runtime into a real
# volume, mounts it into the real Wukong image, and runs the commands the agent
# actually runs, semantic recall included.
#
# Usage: scripts/test-memoria-runtime.sh [runtime-image] [wukong-image]
set -euo pipefail

# Defaults derived from the overlay, not hardcoded: a pinned tag here would go
# stale the moment WUKONG_MEMORIA_VERSION moves, and the test would then verify
# an image nobody deploys.
_overlay="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/docker-compose.memoria.yml"
_memoria_version="$(sed -n 's/.*WUKONG_MEMORIA_VERSION:-\([0-9][0-9.]*\).*/\1/p' "$_overlay" | head -1)"
_node_major="$(sed -n 's/.*WUKONG_MEMORIA_NODE_MAJOR:-\([0-9]\+\).*/\1/p' "$_overlay" | head -1)"
# issue-0051：tag 帶 Node 大版本，與 overlay 的 image 欄位同一個寫法。
RUNTIME_IMAGE="${1:-wukong-memoria-runtime:${_memoria_version:?cannot read WUKONG_MEMORIA_VERSION default from the overlay}-node${_node_major:?cannot read WUKONG_MEMORIA_NODE_MAJOR default from the overlay}}"
# 同一條理由適用於 Wukong image，但這裡原本寫死 v0.21.2——而本腳本存在的核心目的就是
# 驗證 Memoria runtime 與 Wukong image 之間的 Node ABI 配對。拿四個版本前的 image 去驗，
# 驗到的是沒人會部署的組合，而且**不會有任何症狀**：只要 Node 大版本剛好沒動就一直全綠。
# 改成取最近的 release tag。發版 preflight 時新 tag 尚未建立，取到的是上一版——那正確，
# 因為那才是 GHCR 上目前存在的 image。
_latest_tag="$(git -C "$(dirname "$_overlay")" describe --tags --abbrev=0 --match 'v[0-9]*' 2>/dev/null || true)"
WUKONG_IMAGE="${2:-ghcr.io/raybird/wukong:${_latest_tag:-v0.21.2}}"
VOL_RUNTIME="wukong-memoria-runtime-test-$$"
VOL_DATA="wukong-memoria-data-test-$$"
# A pristine, root-owned volume for the unprivileged run; the one above has
# already been written to as root and would mask an ownership bug.
VOL_DATA_NONROOT="wukong-memoria-data-nonroot-$$"
FAILED=0

cleanup() { docker volume rm -f "$VOL_RUNTIME" "$VOL_DATA" "$VOL_DATA_NONROOT" >/dev/null 2>&1 || true; }
trap cleanup EXIT

pass() { echo "✓ $1"; }
fail() { echo "✗ $1" >&2; FAILED=1; }

echo "runtime: $RUNTIME_IMAGE"
echo "wukong:  $WUKONG_IMAGE"
echo

docker volume create "$VOL_RUNTIME" >/dev/null
docker volume create "$VOL_DATA" >/dev/null
docker volume create "$VOL_DATA_NONROOT" >/dev/null

# 這個腳本吃**已建好**的 image，自己不 build。而預設 tag 是從 overlay 的
# WUKONG_MEMORIA_VERSION 讀出來的，所以升級版本號之後第一次跑必然找不到 image——
# 若不先分辨這種情況，錯誤訊息會是「runtime failed to publish」，讀起來像發佈邏輯壞了，
# 而不是「你還沒 build」。實際上就是這樣浪費過一次診斷。
if ! docker image inspect "$RUNTIME_IMAGE" >/dev/null 2>&1; then
    fail "image $RUNTIME_IMAGE 不存在（本腳本不負責 build）"
    echo "    先建它：docker compose -f docker-compose.yml -f docker-compose.memoria.yml build memoria-runtime（版本與 Node 大版本取 overlay 預設，或以 WUKONG_MEMORIA_VERSION、WUKONG_MEMORIA_NODE_MAJOR 指定）" >&2
    exit 1
fi

# Wukong image 改成隨 release tag 走之後，第一次跑會在檢查途中觸發 pull，而 pull 的進度
# 訊息會混進被擷取的輸出裡——實測讓版本字串變成
# `(vUnable to find image ... 1.28.1)`。擷取到的髒字串同樣可能掩蓋錯的版本，所以先拉乾淨。
if ! docker image inspect "$WUKONG_IMAGE" >/dev/null 2>&1; then
    echo "pulling $WUKONG_IMAGE ..."
    docker pull -q "$WUKONG_IMAGE" >/dev/null || {
        fail "無法取得 $WUKONG_IMAGE"
        exit 1
    }
fi

# ── 1. Publish into the volume ──
if docker run --rm -e MEMORIA_DATA_UID=1000 -e MEMORIA_DATA_GID=1000 \
        -v "$VOL_RUNTIME:/out" -v "$VOL_DATA_NONROOT:/data-init" \
        "$RUNTIME_IMAGE" >/dev/null 2>&1; then
    pass "runtime publishes into the shared volume"
else
    fail "runtime failed to publish"
    exit 1
fi

# Publishing twice must be a cheap no-op, not a second 1 GB copy.
if docker run --rm -v "$VOL_RUNTIME:/out" "$RUNTIME_IMAGE" 2>&1 | grep -q "already published"; then
    pass "re-publishing the same version is a no-op"
else
    fail "re-publish did not short-circuit on the version marker"
fi

# issue-0051 SCN-005：標記要帶 Node 大版本。只寫 Memoria 版本時，同一個版本換 Node
# 重建後標記相同，publish 會跳過，volume 留著舊 Node 的原生模組。
runtime_node_major="$(docker run --rm --entrypoint node "$RUNTIME_IMAGE" -p 'process.versions.node.split(".")[0]')"
published_marker="$(docker run --rm -v "$VOL_RUNTIME:/out" --entrypoint cat "$RUNTIME_IMAGE" /out/VERSION)"
if [[ "$published_marker" == *"-node${runtime_node_major}" ]]; then
    pass "published marker names the Node major ($published_marker)"
else
    fail "published marker '$published_marker' does not name the runtime's Node major ($runtime_node_major); a rebuild for another Node would not be republished"
fi

# 既有 volume 的標記是沒有 Node 後綴的舊格式（或另一個 Node 的標記）時，必須重新發佈。
docker run --rm -v "$VOL_RUNTIME:/out" --entrypoint sh "$RUNTIME_IMAGE" \
    -c "printf '%s\n' '${published_marker%-node*}' > /out/VERSION"
# 先存下輸出再比對：publish 印兩行，`| grep -q` 在第一行就結束，第二行寫入時 SIGPIPE，
# 在 pipefail 下整條管線會被當成失敗。
republish_out="$(docker run --rm -v "$VOL_RUNTIME:/out" "$RUNTIME_IMAGE" 2>&1)"
if grep -q "publishing" <<<"$republish_out" &&
        [[ "$(docker run --rm -v "$VOL_RUNTIME:/out" --entrypoint cat "$RUNTIME_IMAGE" /out/VERSION)" == "$published_marker" ]]; then
    pass "a volume carrying the old-format marker (${published_marker%-node*}) is republished"
else
    fail "a volume carrying the old-format marker (${published_marker%-node*}) was not republished"
fi

# ── 2. Everything the agent needs, run inside the Wukong image ──
# Same mounts and env the compose overlay sets, so a break here is a real break.
run_in_wukong() {
    docker run --rm \
        -v "$VOL_RUNTIME:/opt/memoria:ro" \
        -v "$VOL_DATA:/memoria" \
        -e MEMORIA_HOME=/memoria \
        -e LIBSQL_URL=file:/memoria/.memory/vectors.db \
        -e MEMORIA_EMBED_PROVIDER=local \
        -e MEMORIA_VECTOR_RECALL_CMD=/opt/memoria/lib/node_modules/@raybird.chen/memoria/skills/memoria-vector/vector-recall.mjs \
        -e PATH=/opt/memoria/bin:/usr/local/bin:/usr/bin:/bin \
        --entrypoint bash "$WUKONG_IMAGE" -c "$1"
}

# The ABI check, made concrete. `memoria --version` is not enough: it loads no native
# module and exits 0 even when they cannot load (issue-0051 probe.md §5), so the check
# has to open the database.
if out="$(run_in_wukong 'memoria init >/dev/null && memoria --version' 2>&1)"; then
    pass "memoria opens its database under the Wukong image's Node (v$out)"
else
    fail "memoria could not open its database — likely a Node ABI mismatch:"
    printf '%s\n' "$out" | sed 's/^/    /' >&2
    exit 1
fi

# The three commands the host workflow uses. `brief` is why the CLI has to be
# here at all — it is the one with no HTTP endpoint, so a sidecar could not
# serve it.
for cmd in "memoria init" "memoria remember '容器內語意召回驗證：悟空的記憶層'" "memoria brief"; do
    if run_in_wukong "$cmd" >/dev/null 2>&1; then
        pass "${cmd%% *} ${cmd#* } ok"
    else
        fail "failed: $cmd"
    fi
done

# ── 3. Semantic recall, for real ──
# Ingest first: wiring the helper only enables the read side, and an unpopulated
# vector table degrades to the keyword floor while looking healthy.
if out="$(run_in_wukong 'memoria init >/dev/null 2>&1; memoria remember "容器內語意召回驗證：悟空的記憶層" >/dev/null 2>&1; memoria-vector-sync' 2>&1)"; then
    if grep -q "entities embedded" <<<"$out"; then
        pass "vector-sync embedded memories into libSQL"
    else
        fail "vector-sync embedded nothing:"
        printf '%s\n' "$out" | tail -5 | sed 's/^/    /' >&2
    fi
else
    fail "vector-sync failed:"
    printf '%s\n' "$out" | tail -10 | sed 's/^/    /' >&2
fi

# A second sync with nothing new must not warn: since Memoria 1.37 ingest skips rows
# that are already current and reports them as `unchanged`, so `embedded:0` alone is
# not the issue-7 failure (review-fdb04bf S-2).
# Require the positive "nothing new" line too: absence of WARNING alone also holds
# when the second sync fails outright (review-9daf23a N-6).
resync_out="$(run_in_wukong 'memoria init >/dev/null 2>&1; memoria remember "重跑同步" >/dev/null 2>&1; memoria-vector-sync >/dev/null 2>&1; memoria-vector-sync' 2>&1 || true)"
if grep -q "WARNING" <<<"$resync_out" || ! grep -q "nothing new" <<<"$resync_out"; then
    fail "re-running vector-sync with nothing new did not report 'nothing new' cleanly:"
    printf '%s\n' "$resync_out" | tail -3 | sed 's/^/    /' >&2
else
    pass "re-running vector-sync with nothing new does not warn"
fi

# route_mode is the only honest signal here: the call returns ok:true whether or
# not the helper ran. Memoria reports `vector` when the semantic route stood
# alone and `hybrid_vector` when it fused with keyword hits — both mean the
# helper answered. `vector_unavailable` / `vector_timeout` / a bare `keyword` are
# the degraded paths, and they are what a missing helper or model looks like.
out="$(run_in_wukong 'memoria init >/dev/null 2>&1; memoria remember "容器內語意召回驗證：悟空的記憶層" >/dev/null 2>&1; memoria-vector-sync >/dev/null 2>&1; memoria recall "記憶層" --mode vector --json' 2>&1 || true)"
route="$(sed -n 's/.*"route_mode":"\([a-z_]*\)".*/\1/p' <<<"$out")"
case "$route" in
    vector | hybrid_vector)
        pass "semantic recall engaged (route_mode=$route)" ;;
    vector_unavailable | vector_timeout)
        fail "semantic recall degraded ($route) — the helper or its model is missing" ;;
    *)
        fail "unexpected recall route (${route:-none}):"
        printf '%s\n' "$out" | head -3 | sed 's/^/    /' >&2 ;;
esac

# issue-0051 SCN-003：2.0.0 起 ingest 把向量庫切成 WAL。-wal、-shm 在最後一個連線關閉時
# 就被刪掉，看不到，所以看檔頭：第 18、19 位元組是 2 代表 WAL（1 是 rollback journal）。
# 讀 WAL 庫要能寫 -shm，所以接著再做一次語意召回，確認唯讀 runtime 下仍然可用。
wal_out="$(run_in_wukong 'memoria init >/dev/null 2>&1; memoria remember "WAL 檢查" >/dev/null 2>&1; memoria-vector-sync >/dev/null 2>&1
    python3 -c "d=open(\"/memoria/.memory/vectors.db\",\"rb\").read(20); print(\"header=%d%d\" % (d[18], d[19]))"
    memoria recall "WAL" --mode vector --json' 2>&1 || true)"
wal_route="$(sed -n 's/.*"route_mode":"\([a-z_]*\)".*/\1/p' <<<"$wal_out")"
if grep -q "header=22" <<<"$wal_out" && [[ "$wal_route" == vector || "$wal_route" == hybrid_vector ]]; then
    pass "vector store is in WAL mode and semantic recall still works (route_mode=$wal_route)"
else
    fail "vector store is not WAL, or recall degraded after the switch: $(grep -o 'header=[0-9]*' <<<"$wal_out" || echo 'no header'), route_mode=${wal_route:-none}"
fi

# ── 4. The concurrency gate (Memoria issue-8) ──
if run_in_wukong 'grep -q "MEMORIA_VECTOR_MAX_CONCURRENCY" /opt/memoria/bin/memoria' >/dev/null 2>&1; then
    pass "concurrency gate is present in the published wrapper"
else
    fail "the published memoria is not the gated wrapper"
fi

# The gate has to actually hold a second caller off, not merely exist. Two
# concurrent vector recalls with one slot and no willingness to queue: exactly
# one must be turned away onto the keyword floor, and say so.
gate_out="$(run_in_wukong '
    memoria init >/dev/null 2>&1
    memoria remember "並行閘門驗證" >/dev/null 2>&1
    memoria-vector-sync >/dev/null 2>&1
    export MEMORIA_VECTOR_MAX_CONCURRENCY=1 MEMORIA_VECTOR_QUEUE_WAIT_SECS=0
    memoria recall "閘門" --mode vector --json >/tmp/a.out 2>/tmp/a.err &
    memoria recall "閘門" --mode vector --json >/tmp/b.out 2>/tmp/b.err &
    wait
    cat /tmp/a.err /tmp/b.err
' 2>&1 || true)"
if [[ "$(grep -c "falling back to keyword recall" <<<"$gate_out")" -eq 1 ]]; then
    pass "gate admits one semantic recall and sheds the concurrent one"
else
    fail "gate did not shed exactly one of two concurrent semantic recalls:"
    printf '%s\n' "$gate_out" | tail -5 | sed 's/^/    /' >&2
fi

# A default-mode recall must not pay the gate: it never spawns a helper.
if out="$(run_in_wukong 'memoria init >/dev/null 2>&1; MEMORIA_VECTOR_LOCK_DIR=/nonexistent-and-unwritable memoria recall "x" --json' 2>&1)"; then
    if grep -q "running the semantic recall ungated" <<<"$out"; then
        fail "default-mode recall went through the vector gate"
    else
        pass "default-mode recall bypasses the gate"
    fi
else
    fail "default-mode recall failed"
fi

# ── 5. The path that actually ships ──
# Everything above runs as root with a bypassed entrypoint, which hides the two
# things most likely to break in production: the agent runs unprivileged, and
# the data volume arrives root-owned. Go through the real entrypoint (it gosu's
# down to the runtime user) and drive memoria from there. python3 is used only
# because the entrypoint's dispatch will exec it — a bare shell command would be
# rerouted to the wukong binary.
nonroot_out="$(docker run --rm \
    -e USER_ID=1000 -e GROUP_ID=1000 \
    -e MEMORIA_HOME=/memoria \
    -e LIBSQL_URL=file:/memoria/.memory/vectors.db \
    -e MEMORIA_EMBED_PROVIDER=local \
    -e MEMORIA_VECTOR_RECALL_CMD=/opt/memoria/lib/node_modules/@raybird.chen/memoria/skills/memoria-vector/vector-recall.mjs \
    -e PATH=/opt/memoria/bin:/home/wukong/.local/bin:/usr/local/bin:/usr/local/sbin:/usr/sbin:/usr/bin:/sbin:/bin \
    -v "$VOL_RUNTIME:/opt/memoria:ro" \
    -v "$VOL_DATA_NONROOT:/memoria" \
    "$WUKONG_IMAGE" python3 -c "
import subprocess, re
def run(c):
    r = subprocess.run(['bash','-c',c], capture_output=True, text=True)
    return r.returncode, (r.stdout + r.stderr).strip()
print('user=' + run('id -un')[1])
print('init=%d remember=%d brief=%d' % (
    run('memoria init')[0],
    run('memoria remember \"entrypoint path check\"')[0],
    run('memoria brief')[0]))
run('memoria-vector-sync')
rc, out = run('memoria recall \"check\" --mode vector --json')
m = re.search(r'\"route_mode\":\"([a-z_]+)\"', out)
print('route=' + (m.group(1) if m else 'none'))
" 2>&1 || true)"

if grep -q "user=wukong" <<<"$nonroot_out"; then
    pass "entrypoint drops to the unprivileged runtime user"
else
    fail "did not run as the unprivileged user:"
    printf '%s\n' "$nonroot_out" | tail -5 | sed 's/^/    /' >&2
fi
if grep -q "init=0 remember=0 brief=0" <<<"$nonroot_out"; then
    pass "memoria writes to a root-created data volume as the runtime user"
else
    fail "memoria could not write as the runtime user (MEMORIA_HOME ownership):"
    printf '%s\n' "$nonroot_out" | grep -E "init=|user=" | sed 's/^/    /' >&2
fi
if grep -qE "route=(vector|hybrid_vector)" <<<"$nonroot_out"; then
    pass "semantic recall works unprivileged against the read-only runtime"
else
    fail "semantic recall failed on the unprivileged path: $(grep -o 'route=[a-z_]*' <<<"$nonroot_out")"
fi

# ── 6. Memoria 1.x must fail at build time, and say why ──
# issue-0051 SCN-004：Wukong 映像是 Node 24，1.x 的 better-sqlite3 沒有它的 prebuild。
# 不論 runtime 以哪個 Node 建置都要拒絕：.env 同時鎖 1.x 與 NODE_MAJOR=18 時，Node 18 的
# runtime 建得起來，卻會掛到 Node 24 的 agent 上（review-fdb04bf M-1）。
# 只認程序輸出的行（`#步驟 秒數 ` 開頭）：--progress=plain 會把 RUN 原文印出來，原文本來
# 就含這些字，比對整份輸出時拿掉檢查也照樣通過（review-fdb04bf M-2）。
runtime_dir="$(dirname "$_overlay")/docker/memoria-runtime"
for combo in 24:1.28.1 18:1.28.1 24:v1.28.1; do
    guard_out="$(docker build --no-cache --progress=plain --build-arg NODE_MAJOR="${combo%%:*}" \
        --build-arg MEMORIA_VERSION="${combo#*:}" "$runtime_dir" 2>&1 || true)"
    if grep -Eq '^#[0-9]+ [0-9]+\.[0-9]+ .*Set WUKONG_MEMORIA_VERSION' <<<"$guard_out" &&
            ! grep -q "naming to" <<<"$guard_out"; then
        pass "Memoria ${combo#*:} is refused at build time on Node ${combo%%:*}, with the fix named"
    else
        fail "Memoria ${combo#*:} on Node ${combo%%:*} was not refused with a message naming WUKONG_MEMORIA_VERSION:"
        printf '%s\n' "$guard_out" | grep -E "ERROR|error" | tail -3 | sed 's/^/    /' >&2
    fi
done

echo
if [[ $FAILED -eq 0 ]]; then
    echo "all checks passed"
else
    echo "some checks failed" >&2
fi
exit $FAILED
