# Glint Compact

[English](README.md) · [ダウンロード](https://github.com/exthnet/glint-compact/releases/latest) · [元のGlint](https://github.com/Cyronius/glint)

WindowsのCPU・メモリ・GPU・NPUなどの利用率を、**タイトルバーのない一行の最前面ウィンドウ**と**見やすいトレイグラフ**に表示します。

![一行表示の描画例](docs/compact.png)

[Cyronius/glint v0.4.1](https://github.com/Cyronius/glint/tree/v0.4.1)を基にした独立したMITライセンスのフォークです。元の計測処理を利用し、コンパクト表示、項目選択、トレイの配色、配布手順を変更しています。元ツール公式の配布版ではありません。

## 起動と項目の選択

[Releases](https://github.com/exthnet/glint-compact/releases/latest)からZIPを取得して展開し、`GlintCompact.exe`を起動します。SnapdragonなどWindows on ARMは **arm64**、Intel／AMDのPCは **x64** を選んでください。配布バイナリは未署名です。リリースにはSHA-256チェックサムを添付しています。

ウィンドウかトレイアイコンを**右クリック**し、表示する項目のチェックを切り替えます。

| 項目 | 表示 | 内容 |
| --- | --- | --- |
| CPU | C | CPUの稼働時間に基づく利用率 |
| Memory | M | 物理メモリの使用率 |
| GPU | G | 主GPUの最も使用率が高いエンジン種別 |
| Network | NW | 最も利用率が高い物理アダプターのリンク速度に対する割合 |
| NPU | N | ドライバーから取得できるNPU利用率 |
| Disk activity | D | ディスクの稼働率 |
| Firmware temperature | T | ファームウェアが提供する温度センサーの最高値（°C） |
| Disk space (window) | S C:76% D:24% | 固定ドライブごとの使用容量の割合 |

初期状態は `C M G NW`（CPU・メモリ・GPU・Network）です。NPUは初期状態では非表示で、必要な場合にメニューから追加できます。選択はウィンドウとトレイの両方に反映され、保存されます。ディスク容量はドライブごとの値なので、ウィンドウとツールチップに表示し、トレイの棒グラフには含めません。取得できない任意項目は、ウィンドウとツールチップに `--` と表示します。

NPUを中心に監視する場合はNetworkをオフ、NPUをオンにすると `C M G N` になります。`NW` は常にNetwork、`N` は常にNPUです。

## 操作

- ウィンドウを左ドラッグ：位置の変更と保存。
- トレイを左クリック：ウィンドウの表示／非表示。
- 右クリック：項目の選択、サイズ、ログイン時の起動、位置のリセット、終了。
- Small / Normal / Large：Windowsの表示倍率に加えて85%／100%／125%に変更。

標準の4項目表示は96 DPI換算で244×26です。項目数やディスクの数に合わせて幅が変わります。表示中は毎秒、非表示中は2秒ごとに更新します。

![トレイグラフの描画例](docs/tray.png)

各段の左端にある細い色印は、0%でも項目を見分けるための目印です。**その右側の棒の長さ**が利用率です。画像は合成データから生成した拡大例と、16ピクセルの原寸例です。

## 計測について

Windows x64／ARM64で動作する実装です。実機のハードウェア計測はWindows 11のSnapdragon X2 Elite PCで確認しています。ほかの機種のセンサーやドライバーの動作を保証するものではありません。

- CPU利用率はタスクマネージャーの値と一致しない場合があります。
- NPUはWDDMの対応ドライバーとカウンターが必要です。0%という表示だけで、AIアプリがNPUを使ったかどうかは判断できません。
- 温度はファームウェアの温度センサー値で、CPUコア温度ではありません。
- 元の計測処理では、利用率と温度を0～100の範囲に制限しています。
- ディスク容量は約30回の更新ごとに取得します。

設定ファイルは `%APPDATA%\GlintCompact\config.json`、自動起動はユーザーのRunキーの `Glint Compact` です。元のGlintとは設定と起動の識別子を分けています。実行ファイルを移動した場合は「Start with Windows」を一度オフにしてからオンにしてください。

## ソースとライセンス

ビルド方法、チェック、制約は[英語版README](README.md)に記載しています。x64とARM64はそれぞれのWindows CIでビルド・テストし、両方が成功した場合にタグ付きリリースを公開します。

MITライセンスです。[LICENSE](LICENSE)に元の著作権表示を保持しています。元のGlint：Cyrus Attoun、コンパクト版の変更：Glint Compact contributors。
