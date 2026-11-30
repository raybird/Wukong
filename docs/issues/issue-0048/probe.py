"""issue-0048 隔離檢查：記憶整併的摘要請求打到哪個模型。

在拋棄式容器裡（--network none）經映像的 entrypoint 以 wukong 使用者執行，跑真的
OpenCode 與真的 wukong／wukong-schedulerd。模型是本檔內建的假模型（OpenAI 相容，只綁
127.0.0.1），提供三個可區分的模型：OpenCode 預設、Wukong 預設 A、Wukong 預設 B。
判準只看假模型實際收到的 model 欄位，不看 Wukong 的 log。記憶內容全部是合成文字。

用法見同目錄 probe.sh。
"""
import json
import os
import signal
import sqlite3
import subprocess
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PORT = 18080
SUMMARY_MARK = "請把以下記憶濃縮"
OPENCODE_DEFAULT, MODEL_A, MODEL_B = "dflt", "wk-a", "wk-b"
USER_CONFIG = os.environ["OPENCODE_CONFIG"]
SETTINGS = "/tmp/probe-settings.json"
DB = "/tmp/probe-memory.db"
DAEMON_LOG = "/tmp/probe-schedulerd.log"
INTERVAL = 3
ENV = {
    **os.environ,
    "WUKONG_SETTINGS_FILE": SETTINGS,
    "WUKONG_MEMORY_DB": f"sqlite://{DB}",
    "WUKONG_AGENT_CMD": "opencode run",
    "WUKONG_AGENT_TIMEOUT_SECS": "90",
    "WUKONG_MEMORY_CONSOLIDATE_THRESHOLD": "1",
    "WUKONG_MEMORY_AUTO_MAINTENANCE": "1",
}

requests = []
results = []


class FakeModel(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get("content-length", 0))) or b"{}")
        text = json.dumps(body.get("messages", []), ensure_ascii=False)
        requests.append({"model": body.get("model"), "text": text})
        reply = "合成摘要" if SUMMARY_MARK in text else "合成回覆"
        chunks = [
            {"choices": [{"index": 0, "delta": {"role": "assistant", "content": reply},
                          "finish_reason": None}]},
            {"choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}],
             "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}},
        ]
        self.send_response(200)
        self.send_header("content-type", "text/event-stream")
        self.end_headers()
        for chunk in chunks:
            chunk.update(id="c1", object="chat.completion.chunk", created=0, model=body.get("model"))
            self.wfile.write(f"data: {json.dumps(chunk)}\n\n".encode())
        self.wfile.write(b"data: [DONE]\n\n")


def settings(model=None, raw=None):
    with open(SETTINGS, "w", encoding="utf-8") as f:
        if raw is not None:
            f.write(raw)
        else:
            agent = {"default_model": f"fake/{model}"} if model else {}
            json.dump({"agent": agent}, f)


def wukong(*args):
    out = subprocess.run(["wukong", *args], env=ENV, cwd="/workspace", stdin=subprocess.DEVNULL,
                         capture_output=True, text=True, timeout=150)
    if out.returncode != 0:
        print(f"-- wukong {' '.join(args)} exit={out.returncode}\n{out.stderr[-1500:]}")
    return out


def summary_models(token, since):
    return sorted({r["model"] for r in requests[since:]
                   if SUMMARY_MARK in r["text"] and token in r["text"]})


def candidates(scope):
    with sqlite3.connect(f"file:{DB}?mode=ro", uri=True) as db:
        return db.execute(
            "select count(*) from memories where scope=?1 and kind in ('event','note') "
            "and consolidated_into is null", (scope,)).fetchone()[0]


def seed(token):
    scope = f"user:{token}"
    wukong("--scope", scope, f"合成測試訊息 {token}")
    if candidates(scope) == 0:
        raise SystemExit(f"seed failed: no consolidation candidates in {scope}")
    return scope


def check(name, expected, observed, extra=True):
    ok = observed == expected and extra
    results.append(ok)
    print(f"{'PASS' if ok else 'FAIL'}  {name}  expected={expected} observed={observed}")


def wait_for(predicate, timeout):
    end = time.time() + timeout
    while time.time() < end:
        if predicate():
            return True
        time.sleep(0.5)
    return False


def manual_checks():
    settings(MODEL_A)
    since = len(requests)
    scope = seed("ctl1")
    turn = sorted({r["model"] for r in requests[since:] if "ctl1" in r["text"]})
    check("對照組：對話回合使用 Wukong 預設模型", True, MODEL_A in turn)
    print(f"      回合期間收到的模型={turn}")

    since = len(requests)
    wukong("memory", "consolidate", "--scope", scope)
    check("SCN-003 CLI 手動整併", [MODEL_A], summary_models("ctl1", since))

    scope = seed("job1")
    added = wukong("schedule", "add-maintenance", "--name", "probe", "--cron", "0 0 1 1 *",
                   "--scope", scope, "--task", "consolidate")
    job_id = added.stdout.split("已建立排程:")[1].split()[0]
    since = len(requests)
    wukong("schedule", "trigger", "--id", job_id)
    check("SCN-002 排程整併工作", [MODEL_A], summary_models("job1", since))
    wukong("schedule", "rm", "--id", job_id)

    scope = seed("unset1")
    settings(None)
    since = len(requests)
    wukong("memory", "consolidate", "--scope", scope)
    check("SCN-004 沒有預設模型", [OPENCODE_DEFAULT], summary_models("unset1", since))


def daemon_checks():
    settings(MODEL_A)
    seed("auto1")
    since = len(requests)
    log = open(DAEMON_LOG, "w", encoding="utf-8")
    daemon = subprocess.Popen(
        ["wukong-schedulerd", "--tick-secs", "3600", "--maintenance-interval-secs", str(INTERVAL)],
        env=ENV, cwd="/workspace", stdin=subprocess.DEVNULL, stdout=log, stderr=log)
    try:
        wait_for(lambda: candidates("user:auto1") == 0, 60)
        check("SCN-001 自動整理", [MODEL_A], summary_models("auto1", since))

        # 先放壞設定再造資料會讓造資料的回合拿不到模型，所以在 daemon 停住時造資料。
        daemon.send_signal(signal.SIGSTOP)
        seed("auto2")
        settings(MODEL_B)
        since = len(requests)
        daemon.send_signal(signal.SIGCONT)
        wait_for(lambda: candidates("user:auto2") == 0, 60)
        check("SCN-005 改預設模型不重啟", [MODEL_B], summary_models("auto2", since))

        daemon.send_signal(signal.SIGSTOP)
        scope = seed("bad1")
        before = candidates(scope)
        settings(raw="{ 這不是 JSON")
        since = len(requests)
        daemon.send_signal(signal.SIGCONT)
        time.sleep(INTERVAL * 4)
        sent = summary_models("bad1", since)
        check("SCN-006 設定檔損壞時不送摘要請求", [], sent, candidates(scope) == before)
        print(f"      候選筆數 前={before} 後={candidates(scope)}")

        settings(MODEL_A)
        if before and candidates(scope):
            since = len(requests)
            wait_for(lambda: candidates(scope) == 0, 60)
            check("SCN-006 設定修好後恢復", [MODEL_A], summary_models("bad1", since))
        else:
            check("SCN-006 設定修好後恢復", [MODEL_A], [], False)
    finally:
        daemon.send_signal(signal.SIGCONT)
        daemon.terminate()
        try:
            daemon.wait(timeout=20)
        except subprocess.TimeoutExpired:
            daemon.kill()
        log.close()

    scope = seed("once1")
    before = candidates(scope)
    settings(raw="{ 這不是 JSON")
    since = len(requests)
    subprocess.run(["wukong-schedulerd", "--once"], env=ENV, cwd="/workspace",
                   stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=150)
    check("SCN-006 --once 設定檔損壞", [], summary_models("once1", since), candidates(scope) == before)


def main():
    server = ThreadingHTTPServer(("127.0.0.1", PORT), FakeModel)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    models = {m: {"name": m, "tool_call": True} for m in (OPENCODE_DEFAULT, MODEL_A, MODEL_B)}
    with open(USER_CONFIG, "w", encoding="utf-8") as f:
        json.dump({"model": f"fake/{OPENCODE_DEFAULT}", "provider": {"fake": {
            "npm": "@ai-sdk/openai-compatible", "name": "Fake",
            "options": {"baseURL": f"http://127.0.0.1:{PORT}/v1", "apiKey": "unused"},
            "models": models}}}, f)
    for command in (["sha256sum", "/usr/local/bin/wukong", "/usr/local/bin/wukong-schedulerd"],
                    ["opencode", "--version"]):
        print(subprocess.run(command, capture_output=True, text=True).stdout.strip())
    manual_checks()
    daemon_checks()
    print(f"\n{sum(results)}/{len(results)} PASS")
    if os.path.exists(DAEMON_LOG):
        with open(DAEMON_LOG, encoding="utf-8") as f:
            lines = [line for line in f.read().splitlines() if "maint" in line or "consolid" in line]
        print("-- schedulerd 整理相關 log（僅供參考，不作判準）")
        print("\n".join(line[:200] for line in lines[-8:]))
    sys.exit(0 if all(results) else 1)


main()
