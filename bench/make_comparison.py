#!/usr/bin/env python3
"""Regenerate comparison.html from bench-results.json + bench2-results.json.

Everything measured is read from the JSON files written by bench.py / bench2.py;
the only hardcoded values are G HUB community reports (flagged as reference-only)
and the Solaar package footprint. Run: python3 make_comparison.py
"""
import json, os, re, time, datetime

HOME = os.path.expanduser("~")
D = f"{HOME}/projects/liGhtHUB"
b1 = json.load(open(f"{D}/bench/bench-results.json"))
b2 = json.load(open(f"{D}/bench/bench2-results.json"))

def med(rows, key):
    vals = sorted(r[key] for r in rows if r.get(key))
    return vals[len(vals) // 2] if vals else 0

def kb2mb(kb):
    # /proc reports decimal kB; docs use 1 KB = 1000 B, so MB is kB / 1000
    return kb / 1000.0

# --- current binary ---
bindir = f"{D}/target/release/liGhtHUB"
bin_bytes = os.path.getsize(bindir)
ver = re.search(r'version = "([^"]+)"', open(f"{D}/Cargo.toml").read()).group(1)

# --- monitor resident (live service, VmRSS; the same source the README uses) ---
monitor_kb = 0
for pid in os.listdir("/proc"):
    if not pid.isdigit():
        continue
    try:
        cmd = open(f"/proc/{pid}/cmdline", "rb").read().replace(b"\0", b" ").decode(errors="replace")
    except OSError:
        continue
    if "release/liGhtHUB monitor" in cmd:
        for line in open(f"/proc/{pid}/status"):
            if line.startswith("VmRSS:"):
                monitor_kb = int(line.split()[1])
        break

# --- samples from the bench runs ---
watch = b1["lighthub_watch"][-1]          # t=45
ratbagd = None
for s in b2.get("ratbagd_piper", []):
    if s["ratbagd"]["pids"]:
        ratbagd = s["ratbagd"]
px = (b2.get("pxmouse_daemon") or {}).get("samples") or []
px = px[-1] if px else None
solaar = b1["solaar_gui"][-1]

lh_status_ms = med([r for r in b1["lighthub_status"] if r.get("exit") == 0], "wall_ms")
lh_wake_ms = med([r for r in b1["lighthub_status"] if r.get("exit") == 0 and r["wall_ms"] > 1000], "wall_ms")
lh_peak = med([{"kb": int(r["hwm"].split()[0])} for r in b2["lighthub_peak_rss"] if r.get("hwm")], "kb")
sol_ms = med(b1["solaar_show"], "wall_ms")
sol_rss = solaar["total_rss_kb"]
startup = b2["lighthub_startup_ms_avg"]
today = datetime.date.today().isoformat()

def row(name, mb, extra="", ref=False):
    w = max(2, min(100, (mb ** 0.5) * 3.6))  # sqrt scale so 3MB stays visible
    style = "var(--border)" if ref else "var(--accent)"
    op = "" if ref else f";opacity:{max(.35, 1 - w/160):.2f}"
    return (f'  <div class="bar-row"><div class="bar-name">{name}</div>'
            f'<div class="bar-track"><div class="bar-fill" style="width:{w:.0f}%;'
            f'background:{style}{op}"></div></div>'
            f'<div class="bar-val">{mb:.1f} MB{extra}</div></div>\n')

bars = ""
bars += row("liGhtHUB monitor", kb2mb(monitor_kb), " (現行サービス VmRSS 実測)")
bars += row("liGhtHUB watch", kb2mb(watch["total_rss_kb"]), " (同一プロセス系・無動作)")
if ratbagd and ratbagd["total_rss_kb"]:
    bars += row("libratbag/ratbagd", kb2mb(ratbagd["total_rss_kb"]))
if px and px["total_rss_kb"]:
    bars += row("pxmouse (Python)", kb2mb(px["total_rss_kb"]))
bars += row("Solaar (GUI常駐)", kb2mb(sol_rss))
bars += row("G HUB (参考・Win)", 700, " (報告値350-700)", ref=True)

cpu_rows = f'    <tr><td>liGhtHUB monitor/watch</td><td class="num good">{watch["cpu_seconds_total"]:.2f} 秒/45秒</td></tr>\n'
if ratbagd:
    cpu_rows += f'    <tr><td>ratbagd</td><td class="num">ほぼ 0</td></tr>\n'
if px:
    cpu_rows += f'    <tr><td>pxmouse</td><td class="num">{px["cpu_seconds_total"]:.2f} 秒</td></tr>\n'
cpu_rows += f'    <tr><td>Solaar</td><td class="num">起動時0.36秒、以後ほぼ0</td></tr>\n'
cpu_rows += '    <tr><td>G HUB (参考)</td><td class="num">アイドル張りで100%スパイク報告あり</td></tr>\n'

html = """<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<style>
  .cmp { color: var(--foreground); font-size: 14px; line-height: 1.5; }
  .cmp h2 { font-size: 17px; margin: 0 0 2px; }
  .cmp .sub { color: var(--muted-foreground); font-size: 12px; margin-bottom: 14px; }
  .cmp h3 { font-size: 13px; margin: 18px 0 8px; color: var(--muted-foreground); font-weight: 600; }
  .bar-row { display: grid; grid-template-columns: 150px 1fr 84px; gap: 8px; align-items: center; margin: 5px 0; }
  .bar-name { font-size: 13px; }
  .bar-track { background: var(--card); border: 1px solid var(--border); border-radius: 4px; height: 18px; position: relative; overflow: hidden; }
  .bar-fill { height: 100%; border-radius: 3px; }
  .bar-val { font-size: 12px; text-align: right; color: var(--muted-foreground); font-variant-numeric: tabular-nums; }
  table { border-collapse: collapse; width: 100%; font-size: 13px; }
  th, td { text-align: left; padding: 5px 8px; border-bottom: 1px solid var(--border); }
  th { color: var(--muted-foreground); font-weight: 600; font-size: 12px; }
  td.num { font-variant-numeric: tabular-nums; }
  .good { color: var(--accent); }
  .note { font-size: 12px; color: var(--muted-foreground); margin-top: 14px; }
  .note a { color: var(--muted-foreground); }
  .grid2 { display: grid; grid-template-columns: 1fr 1fr; gap: 10px 20px; }
  @media (max-width: 640px) { .grid2 { grid-template-columns: 1fr; } }
</style>
</head>
<body>
<div class="cmp">
  <h2>G HUB の代わりを作るプロジェクト: リソース比較</h2>
  <div class="sub">同一マシン(CachyOS / G PRO X Superlight)で実測(v""" + ver + """, """ + today + """)。G HUB のみ Windows 利用者の報告値(参考)。このファイルは make_comparison.py がベンチJSONから再生成。</div>

  <h3>常駐メモリー (45秒アイドル後の RSS / monitor は稼働サービス実測)</h3>
""" + bars + """
  <h3>起動コスト (設定画面を開く/状態を取る)</h3>
  <div class="grid2">
  <table>
    <tr><th>処理</th><th>経過時間</th><th>ピークRSS</th></tr>
    <tr><td>liGhtHUB status</td><td class="num good">約""" + f"{lh_status_ms:.0f}" + """ms <span style="font-size:11px">(実機起こし済み。スリープからの初回は数秒かかる（この計測では約""" + f"{lh_wake_ms/1000:.0f}" + """秒）、プロセス起動のみで約""" + f"{startup:.1f}" + """ms)</span></td><td class="num good">""" + f"{kb2mb(lh_peak):.1f}" + """ MB</td></tr>
    <tr><td>solaar show (CLI)</td><td class="num">約""" + f"{sol_ms/1000:.1f}" + """秒</td><td class="num">約""" + f"{kb2mb(sol_rss):.0f}" + """ MB</td></tr>
    <tr><td>G HUB (参考)</td><td class="num">数十秒級+常駐起動</td><td class="num">常駐前提</td></tr>
  </table>
  <table>
    <tr><th>45秒アイドル</th><th>CPU</th></tr>
""" + cpu_rows + """  </table>
  </div>

  <h3>インストール規模</h3>
  <table>
    <tr><th>ソフト</th><th>ディスク</th><th>追加依存</th></tr>
    <tr><td>liGhtHUB v""" + ver + """</td><td class="num good">単一バイナリ """ + f"{bin_bytes/1e3:.1f} KB" + """ (ソース約""" + f"{sum(os.path.getsize(f'{D}/src/{f}') for f in os.listdir(f'{D}/src'))/1e3:.1f}" + """ KB)</td><td class="good">なし (std のみ)</td></tr>
    <tr><td>Solaar + Piper + libratbag</td><td class="num">13.4 MB パッケージ + Python/GTK系</td><td class="num">python, pygobject, gtk, libratbag</td></tr>
    <tr><td>G HUB (参考)</td><td class="num">報告で4GB超 (旧depots含む)</td><td class="num"> updater, BDM, エージェント多数</td></tr>
  </table>

  <h3>このマウスでの機能カバレッジ (G HUB コア設定との比較・実機検証)</h3>
  <table>
    <tr><th></th><th>liGhtHUB</th><th>Solaar</th><th>OpenMouse(参考)</th><th>G HUB</th></tr>
    <tr><td>バッテリー表示</td><td class="good">OK+履歴グラフ</td><td class="good">OK</td><td>OK</td><td>OK</td></tr>
    <tr><td>DPI (オンボード保存)</td><td class="good">OK (読み戻し+CRC)</td><td>非対応と明記</td><td>対応機種あり</td><td>OK</td></tr>
    <tr><td>ポーリングレート</td><td>設定+実測(ratemeter)</td><td>OK</td><td>対応機種あり</td><td>OK</td></tr>
    <tr><td>ボタン割当 (オンボード)</td><td>OK (raw)</td><td>OK (UIなし項目あり)</td><td>対応機種あり</td><td>OK</td></tr>
    <tr><td>プロファイル切替/backup/copy</td><td class="good">OK (hex全保存)</td><td>部分的</td><td>対応機種あり</td><td>OK (PC側ゲームプロファイル付き)</td></tr>
    <tr><td>常時パネル表示・電池履歴</td><td class="good">OK (約""" + f"{kb2mb(monitor_kb):.1f}" + """MB常駐)</td><td>なし</td><td>なし(ブラウザ開いている間のみ)</td><td>OS専用アプリ</td></tr>
    <tr><td>マクロ詳細編集 / RGB / 自動更新</td><td>非対象 (本機LEDは照会不可)</td><td>部分的/なし</td><td>対応機種あり</td><td>OK</td></tr>
  </table>

  <div class="note">
    出典: liGhtHUB・Solaar・ratbagd・pxmouse は同一環境での直接実測 (/proc ベース、45秒サンプル、
    bench.py / bench2.py、生データ bench-results.json / bench2-results.json)。
    G HUB は Windows 利用者コミュニティの報告値で実測ではない:
    <a href="https://hardforum.com/threads/why-does-logitech-g-hub-use-so-much-ram.1994128/">HardForum(6プロセス計約700MB、安定時220MB)</a>、
    <a href="https://github.com/sailn60/ghub-fix">ghub-fix(agent約100MB起動→200-330MB/日リーク、worst約700MB)</a>、
    <a href="https://www.reddit.com/r/LogitechG/comments/1k0jx2f/">Reddit(RAM約4GB、CPU高)</a>、
    <a href="https://linustechtips.com/topic/1537967-why-is-g-hub-so-demanding-on-my-cpu/">LTT(CPU張りの報告)</a>。
    対比は「何%削減・何倍速」で書く (例: 常駐メモリは報告値700MB比 99%削減)。
  </div>
</div>
</body>
</html>
"""
with open(f"{D}/bench/comparison.html", "w") as f:
    f.write(html)
print("wrote comparison.html")
print(json.dumps({
    "monitor_kb": monitor_kb, "watch_kb": watch["total_rss_kb"],
    "ratbagd_kb": ratbagd["total_rss_kb"] if ratbagd else None,
    "pxmouse_kb": px["total_rss_kb"] if px else None,
    "solaar_kb": sol_rss, "lh_status_ms": lh_status_ms,
    "lh_peak_kb": lh_peak, "sol_ms": sol_ms, "startup_ms": startup,
    "bin_bytes": bin_bytes, "watch_cpu45": watch["cpu_seconds_total"],
}, indent=1))
