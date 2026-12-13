<!-- lang: ja / os: linux -->

英語版: [en/linux/monitor.md](../../en/linux/monitor.md)

# monitorとappletの構成（Linux）



## 構成（2つの部品）

```
liGhtHUB monitor 60            Plasma 6 applet
（user service・約2.7MB） ---> status.json --->（ファイルを読むだけ）
```

- **monitor** がデバイスと会話する側です。60秒ごとに小さな status JSON を
  書く＋デバイスが設定変更・リンクの通知を送った時は即座に再取得。
  電池履歴（変化点のみ・約12時間分）も保存します。低バッテリー通知
  （20%以下で1回、10%以下で緊急度を上げてさらに1回。しきい値を跨いだ縁のみで
  発火、充電中は抑止、25%以上で再構え）は必要な時だけ `notify-send` を
  起動します（追加の常駐プロセスなし）。
- **applet** はデバイスに一切触れません。そのJSONを5秒ごとに読むだけ
  （ファイルI/Oのみ）。電池グリフの中に %（充電中は稲妻マーク）、その下に
  現在DPI。ツールチップには最終更新時刻、電池履歴のスパークライン、そして
  **稼働中のmonitorのバージョン**（status.json の `ver`。表示される版＝
  実際に動いている版）を表示します。

## マウスを2台つないでいるとき

status.json は1台ぶんです。何を書くかは CLI と同じ規則で、`liGhtHUB devices`
に出る順に試し、**最初に答えた1台**を書きます。寝ているマウスは
答えないので起きている方が書かれ、起きた方が先に答えると表示も入れ替わります。

`liGhtHUB device <語>` で1台に固定できます。固定された monitor はその1台だけを
開こうとするので、そのデバイスがスリープ中は status.json に
`"ok": false, "error": "デバイス取得不可"` が書かれ、applet は「計測待ち」の
表示になります（最大10秒ごとにもう一度つなぎに行くので、起きれば戻ります）。
`liGhtHUB device clear` で解除して、「応答した方」に戻せます。

## 設定の保存場所

`monitor on|off` と `device` の pin は `~/.config/liGhtHUB/config.toml`
に保存されます（0.1.17 までこのファイルは status.json と同じ runtime dir に
あり、ログアウトで消えていました。そこに有った設定は初回に1度だけ自動で
引っ越します）。常駐中の monitor は設定を読み直さないので、pinを変えたら
`systemctl --user restart liGhtHUB-monitor.service` で反映させてください。
