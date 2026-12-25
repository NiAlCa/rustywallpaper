<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <b>日本語</b> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets-logo/rustywallpaper-lockup-for-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets-logo/rustywallpaper-lockup-for-light.svg">
    <img src="assets-logo/rustywallpaper-lockup-for-light.svg" alt="RustyWallpaper" width="560">
  </picture>
</p>

<p align="center">
  <b>Rust でゼロから構築された、Windows 10 および 11 用のライブ壁紙。</b><br>
  ビデオ、静止画像、GIF、Web ページ、デスクトップ アイコンの背後にある Wallpaper Engine シーン。<br>
  すべてのディスプレイのスタジオ、31 個のデスクトップ ウィジェット、エンジンの動作をライブで確認できます。
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>272 MB</h3>3 台のディスプレイでの 4K ビデオ用のプライベート メモリ<br><sub>frame-rust 2.3.3: 1,877 MB</sub></td>
    <td align="center" width="25%"><h3>31</h3>デスクトップウィジェット<br><sub>時計、ワールドタイム、イコライザー、システム統計</sub></td>
    <td align="center" width="25%"><h3>12</h3>スタジオ言語<br><sub>トルコ語、ドイツ語、ヒンディー語、マラヤラム語、グジャラート語など</sub></td>
    <td align="center" width="25%"><h3>5</h3>壁紙の種類<br><sub>ビデオ、画像、GIF、Webページ、シーン</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="MIT License"></a>
</p>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-setup-x64.exe"><img src="https://img.shields.io/badge/Download_for_Windows-FF6A1F?style=for-the-badge&logo=windows11&logoColor=white" alt="Download the installer"></a>
  <a href="https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-x64.zip"><img src="https://img.shields.io/badge/Portable_zip-232326?style=for-the-badge" alt="Download the portable zip"></a>
</p>

<p align="center">
  <img src="docs/screenshots/studio-installed.png" alt="RustyWallpaper studio: the installed wallpaper library, the active video wallpaper and its inspector" width="100%">
</p>

<p align="center">
  <a href="#install"><b>インストール</b></a> ·
  <a href="#what-it-does"><b>主な機能</b></a> ·
  <a href="#screenshots"><b>スクリーンショット</b></a> ·
  <a href="#benchmarks"><b>ベンチマーク</b></a> ·
  <a href="#under-the-hood"><b>内部の仕組み</b></a> ·
  <a href="#build"><b>ビルド</b></a>
</p>

<a id="install"></a>
## インストール

> **必要なもの:** Windows 10 (バージョン 2004 以降) または Windows 11、x64、および Direct3D 11 GPU。 Web壁紙はWebView2を使用しています。

[v0.5.2 リリース](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.2) からダウンロードします。

| [インストーラー](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-setup-x64.exe) | [ZIP](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-x64.zip) |
|---|---|
| `rustywallpaper-0.5.2-setup-x64.exe` | `rustywallpaper-0.5.2-x64.zip` |
| `%LOCALAPPDATA%\Programs\RustyWallpaper` へのユーザーごとのインストール、[スタート] メニューのショートカット、オプションのデスクトップ アイコン、およびアンインストール エントリ。管理者権限がありません。 | 任意の場所に解凍して、`rustywallpaper.exe` を実行します。 `rustywallpaper.exe` と `rustywallpaper-engine.exe` は一緒に保管してください。スタジオ自体がエンジンを始動します。 |

> `%LOCALAPPDATA%\RustyWallpaper` のライブラリと設定はアンインストール後も残ります。バイナリはコード署名されていないため、SmartScreen は一度尋ねる可能性があります。

## ハイライト

| 壁紙とシーン | ディスプレイとプレイリスト | 再生コントロール |
|---|---|---|
| ビデオ、静止画、GIF、Web ページ、Wallpaper Engine シーンを 1 つのライブラリにまとめました。 Explorer の背後および rustyfiles シェル モードで動作します。 | ディスプレイごとの壁紙とプレイリスト、クローンとスパンのレイアウト、モニター マップ、および <kbd>Win</kbd>+<kbd>T</kbd> の壁紙ピッカーをどこからでも利用できます。 | 31 個のデスクトップ ウィジェット、4 つのフィット モード、トランジション、速度、オーディオ、フレーム キャップ、一時停止ルール、昼/夜の壁紙、アクセント カラー。 |

- **状態を示すスタジオ** タイトル バーの丸印には、どの壁紙がライブであり、なぜ一時停止されているかが示されます。カーソルを置くと各表示が表示されます。
- **キーボード。** <kbd>Ctrl</kbd>+<kbd>K</kbd>、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd>、または <kbd>F1</kbd> はコマンド パレットを開きます。 <kbd>Win</kbd>+<kbd>T</kbd> は、全画面壁紙ピッカーを開きます。
- **実数値を含むパフォーマンス ページ。** ライブ エンジンの CPU (1 コアの %)、メモリ、存在率、デコーダー数、稼働時間、1 分間のトレースとこの PC が処理できるプリセット。
- **重いビデオには軽いコピー。** 小さい ffmpeg コピーを作成し、オリジナルの代わりに再生し、オリジナルはそのままにしておきます。
- **実際に編集可能なシーン。** Wallpaper Engine `.pkg` シーンは、レイヤー、エフェクト、パーティクル、スクリプトとともに実行されます。シーンのユーザー プロパティはインスペクターで編集されます。
- **4K ビデオのメモリ。** 3 つのディスプレイ上の 4K ビデオは、frame-rust の libmpv パイプラインの 1,877 MB に対して、ここでは 272 ～ 273 MB のプライベート メモリを使用します。 [ベンチマーク](#benchmarks)を参照してください。
- **さらなるコントロール。** 自動一時停止ルール、バッテリーおよびリモート セッション ルール、昼/夜のスケジュール、プレイリストのシャッフルとループ、セットアップ ファイルのエクスポートとインポート。

<a id="screenshots"></a>
## スクリーンショット

| ウィジェット | ディスプレイ |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets page: active desktop widgets and live previews" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Displays page: monitor map and per-display wallpaper cards" width="100%"> |
| **31 ウィジェット:** 時計、ワールドタイム、イコライザー カード、レイアウト エディター、ライブ プレビュー。 | **各モニターを個別に:** レイアウトをマッピングし、ディスプレイごとに壁紙を割り当て、壁紙をマップ上にドラッグします。 |
| **設定** | **パフォーマンス** |
| <img src="docs/screenshots/studio-preferences.png" alt="Preferences page: appearance, playback and lighter copies" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Performance page: live engine trend and playback presets" width="100%"> |
| アクセントカラー、フォント、テキストサイズ、アニメーション、トランジション、再生、軽量コピー。 | ライブ CPU とメモリのトレース、画質プリセット、フレーム レート、レンダリング サイズ、品質ガバナ。 |

<a id="what-it-does"></a>
## 主な機能

- **壁紙を選択します。** ビデオ、静止画像、GIF、Web ページ、および Wallpaper Engine `.pkg` シーン。 **+ 追加** を使って追加するか、ファイルやフォルダーをウィンドウにドロップします。`%LOCALAPPDATA%\RustyWallpaper\library`に残ります。
- **適用して配置します。** **適用**を使用して、選択した壁紙を画面に配置します。各ディスプレイには独自の壁紙やプレイリストを設定でき、**クローン** モードや **スパン** モードも使用できます。
- **再生を調整します。** フィット、フィル、ストレッチ、センタリング。再生速度。クロスフェードまたはサークルリビールトランジション。 5 つの視覚的な調整。オーディオ;フレームレートの上限。一時停止ルール。昼/夜の壁紙。アクセントカラー。
- **ウィジェットを使用します。** 時計、ワールドタイム、イコライザーを含む 31 個のデスクトップ ウィジェット。共有レイアウトまたは独自の壁紙を選択し、ウィジェットのプレビューと位置を編集します。
- **キーボードから制御します。** <kbd>Ctrl</kbd>+<kbd>K</kbd>、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd>、または <kbd>F1</kbd> はコマンド パレットを開きます。壁紙の名前を入力し、<kbd>Enter</kbd> を押して適用するか、**環境設定に移動** や **サウンドのミュート/ミュート解除** などのスタジオ コマンドを選択します。 <kbd>Win</kbd>+<kbd>T</kbd> はどこでも壁紙ピッカーを開きます。
- **パフォーマンス。** このページには、ライブ コスト カードが表示されます。直近 1 分間のエンジン CPU (1 コアの %)、現在のレート、メモリ、デコーダー、稼働時間、およびこの PC がサポートする品質プリセットが表示されます。
- **軽量のコピー。** サイズが大きいビデオ用に軽量の ffmpeg コピーを作成し、代わりにそれを再生します。
- **間違いを元に戻します。** プレイリストの削除またはクリア、プレイリスト項目の削除、およびデフォルトのリセットでは、6 秒間の「元に戻す」トーストが残ります。
- **セットアップをポータブルに保ちます。** 壁紙を割り当て、プレイリストを保存し、セットアップ ファイルをエクスポートして、別の PC にインポートします。更新チェックでは、新しいバージョンのみが報告されます。それ自体は何もダウンロードまたはインストールされません。

<details>
<summary><b>各機能の詳細</b></summary>

**壁紙。** ビデオ ファイル、静止画像、GIF。 Web ページ (`.html`、または `web` タイプの `project.json` を持つフォルダー); Wallpaper Engine シーン (`.pkg` アーカイブまたはシーン フォルダー)。ライブラリ内のすべてのエントリには種類のバッジが付いており、カーソルを置くとそのサイズが表示されます。

**ディスプレイとプレイリスト** 各ディスプレイは独自の壁紙またはプレイリストを取得します。 **クローン**はすべてのディスプレイを 1 つの壁紙で埋め、**スパン**は壁紙を横に広げます。 「ディスプレイ」ページでは、すべてのモニターがマップされ、壁紙カードがリストされます。カードをモニターにドラッグして壁紙を設定します。プレイリストは順番に再生されるか、シャッフルされて再生されます。

**再生。** フィット モードは塗りつぶし、フィット、ストレッチ、中央揃えです。スピード;クロスフェードまたはサークル表示トランジションとその長さ。 5 つの視覚調整 (明るさ、コントラスト、彩度、色相、シャープネス)。オーディオの音量とミュート。フレームレートの上限。全画面アプリ、集中アプリ、覆われたディスプレイ、バッテリー電源、リモート セッション、昼夜スケジュールの一時停止ルール。

**ウィジェット** 時計、ワールドタイム、イコライザー、システム統計を含む 31 個のデスクトップ ウィジェット。共有レイアウトまたは独自の壁紙を選択し、エディターの横にあるライブ プレビューで選択したウィジェットのプロパティを編集し、位置をドラッグして所定の位置にロックします。

**パフォーマンス。** ライブ コスト カードには、過去 1 分間に 2 秒ごとにサンプリングされた 1 コアのシェアとしてのエンジン CPU、この PC の合計に対するプライベート メモリ、現在のレート、デコーダ数、稼働時間、およびこの PC の層がサポートする品質プリセットが表示されます。

**コマンド パレット。** <kbd>Ctrl</kbd>+<kbd>K</kbd>、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd>、または <kbd>F1</kbd> で開きます。壁紙とコマンドをフィルタリングするために入力します: すべてのページ、適用、一時停止、ミュート、デスクトップの復元、ライブラリ、ライブラリ フォルダの更新、壁紙の追加、フィット モード、アニメーション設定、環境設定のリセット。矢印キーが移動し、<kbd>Enter</kbd> が行を実行し、<kbd>Esc</kbd> が閉じます。

**軽量コピー。** プリセットまたはカスタム設定を使用して、サイズの大きいビデオの小さい ffmpeg コピーを作成し、オリジナルの代わりに再生し、オリジナルはそのままにします。エンコードは半分のコアで通常よりも低い優先度で実行され、要求された場合は最初に要求されます。

**シーンと Web。** 選択したシーンまたは Web プロジェクトは、インスペクターに `project.json` プロパティ (スイッチ、選択肢、テキスト、色、スライダー) をリストします。編集内容は `web-props.json` に保存され、エンジンに送信されます。 Web とシーンの壁紙は窓で覆われている間一時停止します。

**セットアップ ファイル。** エクスポートでは、設定、ウィジェット プロファイル、プレイリスト、お気に入り、ライブラリ リストが 1 つの JSON ファイルに書き込まれます。インポートはそれらを再度ロードし、不足しているメディアを報告します。

**診断。** `studio.log`、`crash.log`、および `glass.log` は `%LOCALAPPDATA%\RustyWallpaper` 内にあります。環境設定には **ログ フォルダーを開く** があり、リポジトリにはバグと機能に関する問題フォームが含まれています。

</details>

### 0.5.2の新機能

- スタジオ全体で 12 の言語を話します: トルコ語、ドイツ語、スペイン語、フランス語、ブラジル系ポルトガル語、ロシア語、簡体字および繁体字中国語、日本語、ヒンディー語、マラヤーラム語、グジャラート語。 `look.json` の `language`、`--lang`、Windows と続きます。未知の言語は英語に戻ります。
- スタジオは rustyfiles の `look.json` に従っています: テーマと色、アクセント、フォントとテキスト サイズ、言語、ウィンドウの材質、HyperGlass。ファイルがなければ、古い RustyFiles `settings.toml` を読み取ります。 Windows 10 2004 以降がサポートされており、Mica が使用できないソリッド ウィンドウが付いています。
- Web およびシーンの壁紙はウィンドウで覆われている間一時停止し、完全に覆われた出力ではフレームが進みません。 1 つのレンダラー内の表示可能なモニターは、デコードと単一のアドバンスを共有します。
- 選択したガラス タブはより透明なレンズになり、ウィンドウを最大化すると平らになります。
- 軽量のコピーは、半分のコアで通常よりも低い優先度でエンコードされ、コピーを作成する前に確認を求められた場合に確認メッセージが表示されます。
- ライブ コストでは、エンジン自体の CPU とプライベート メモリがこの PC のシェアとして、合計 RAM とコア数とともにレポートされます。
- 診断: `studio.log`、`crash.log`、`glass.log`、[ログ フォルダーを開く] ボタン、および GitHub のバグと機能のフォーム。
- Windows 10 のクラシック シェル検出が修正されたため、DefView を失った Progman も引き続きシェルとしてカウントされます。
- README には、ロゴ、スクリーンショット、ハイライトを含む新しいフロント ページがあり、12 言語すべてに翻訳されています。

### 0.5.1 の新着点

- タイトル バーのピルには、壁紙が一時停止されている理由 (「一時停止中・このディスプレイの全画面表示」、「一時停止中・アプリ ルールによって一時停止中」) が示され、ホバー時の各ディスプレイがリストされます。
- ライブラリ タイルには、カーソルを置くとファイルのサイズに応じた種類のバッジ (ビデオ、シーン、Web、GIF、画像) が表示されます。
- **Ctrl+K** は **Ctrl+Shift+P** の横にコマンド パレットを開きます。壁紙の名前を入力するとリストが表示され、Enter キーを押して適用します。ディスプレイへの移動とサウンドのミュート/ミュート解除を追加します。
- プレイリストの削除またはクリア、プレイリスト項目の削除、およびデフォルトのリセットでは、「元に戻す」を伴うトーストが 6 秒間残ります。
- [ディスプレイ] ページでは、マップの上にある壁紙カードがドラッグ可能です。モニターに壁紙をドロップすると、その表示が与えられます。
- パフォーマンスはライブ コスト カードで開きます。エンジン独自の CPU が最後の 1 分間のバー トレースとして 2 秒ごとにサンプリングされ、この PC の層がサポートする品質プリセットがワンクリックで表示されます。
- 空のライブラリーは空になるのではなくドロップを招きます。

<a id="benchmarks"></a>
## ベンチマーク

このマシンで 2026 年 12 月 25 日に測定: **i7-7700K、GTX 1080、16 GB RAM、5040×1920 の 3 つのディスプレイ**。各実行は 10 秒のサンプルの前に安定しました。 CPU は 1 つのコアのシェアです。メモリはプライベートバイトです。

| ワークロード、3 つの出力 | RustyWallpaper CPU | RustyWallpaperプライベートMB | frame-rust 2.3.3 CPU | frame-rustプライベートMB |
|---|--:|--:|--:|--:|
| 4Kビデオ | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| アニメーション化された 2 レイヤー `.pkg` シーン | 2.7 / 2.7% | 157 | 1.4 / 1.6% | 149 |
| 静的 2 レイヤー `.pkg` シーン | 0.4 / 0.6% | 147 | 0.0 / 0.3% | 145 |

- それぞれ 2 回実行。frame-rust の動画の行は同梱の `libmpv-2.dll`（libmpv 2.7）、バックエンド `gpu-next-zero-copy`、3 出力すべてハードウェアデコードで、16.9%、プライベート 1877 MB です。こちらは 12.0-12.4%、272-273 MB です。
- どちらも最初のフレームの後に静止シーンをパークします。1 回のペイント、GPU アイドル、ワーキング セットのトリミング、その後は何かが変化するまで何もしません。 frame-tools はイベントを待ちます。このエンジンは 1 秒間に 2 回起動して監視します。

<details>
<summary><b>あらゆる測定とその測定方法</b></summary>

同じシーン、プライベート メモリに対するワーキング セット (30 fps、3 出力):

| プログラム | ワーキングセット MB | プライベート MB |
|---|---|---|
| RustyWallpaper エンジン、アニメーション `.pkg` | 19 / 20 | 157 |
| RustyWallpaper エンジン、静止 `.pkg` | 4.6 | 147 |
| frame-rust 2.3.3 `frame-tools run-scene`、アニメーション `.pkg` | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`、静止 `.pkg` | 2 / 4 | 145 |

実際の Wallpaper Engine シーン: 「Stray Feline」(ワークショップ 3085606089: 13 レイヤー、2 つのエフェクト、2 つのパーティクル システム、1 つのパペット、8 つのスクリプト)、30 fps、70 秒で固定、その後 8 秒の 5 つのサンプル、中央値 (範囲):

| プログラム | ディスプレイ（解像度） | CPU（1 コアの %） | ワーキングセット MB | プライベート MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| RustyWallpaper エンジン | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| RustyWallpaper エンジン | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- どちらも既定では全ディスプレイを覆います。1 台の行は各エンジン自身の設定を使います。frame-rust は `--monitor`、このエンジンは `behavior.only_output` = `"primary"`（スタジオの単一出力の設定で、ディスプレイの安定した識別子も指定できます）。名前が一致しないときは全出力に戻ります。frame-tools は `--fps 30 --no-pause --mute`、このエンジンは既定の 30 fps で走らせました。
- 安定した待機時間はワーキング セットにとって重要です。このエンジンは起動後、その後 60 秒ごとにトリミングするため、起動後 12 秒後に採取されたサンプルは、安定した 37 ～ 40 MB ではなく、トリミング前のワーキング セット (3 台のディスプレイで 191 ～ 195 MB) を読み取ります。
- CPU の範囲は広く、重複しています。 2 つのエンジン間のギャップは、このシーンのランツーランの広がり内にあります。プライベート メモリは近くにあります。新しいシーンの最初のフレームの後、このエンジンはスクリプトのガベージを収集し、ワーキング セットをトリミングします (ロード時に frame-tools が行うように)。これにより、3 ディスプレイの数値が 299 ～ 301 MB から 290 ～ 294 MB に移動しました。一方、frame-tools の 289 ～ 294 MB は、299 ～ 301 MB から 290 ～ 294 MB に移動しました。単一ディスプレイの数字は動かなかったので (前後 259)、3 ディスプレイのゲインは小さいものとして扱います。ディスプレイ 1 台: frame-tools' 254 に対して 260 MB。
- Wallpaper Engine 本体（`wallpaper64.exe`）はここに入っていないので、その行は測れません。frame-rust の README では同じシーンを別のマシン、Ryzen 9 8945H / Radeon 780M、1080p30 で、frame-rust がワーキングセット 44.9 MB / プライベート 226.0 MB、Wallpaper Engine が 202.3 / 308.6 MB としています。

</details>

## 使い方

- **+追加**を使用するか、ウィンドウにファイルまたはフォルダをドロップして、**壁紙を追加**します。
- **適用** は、選択した壁紙を画面に表示します。各ディスプレイには独自の壁紙またはプレイリストを含めることができます。クローン モードとスパン モードも機能します。
- <kbd>Win</kbd>+<kbd>T</kbd> は、どこからでも全画面の壁紙ピッカーを開きます。トレイアイコンはスタジオを取り戻します。
- **設定:** クロスフェードまたはサークル表示トランジション、速度、フィット、5 つの視覚調整、オーディオ、fps キャップと一時停止ルール、昼/夜の壁紙、アクセント カラー、起動と更新のチェック。
- **追加機能:** 31 個のデスクトップ ウィジェット、インスペクターで編集されたシーン ユーザー プロパティ、特大ビデオ用の ffmpeg 「ライト」コピー、パフォーマンス ページの品質プリセットおよびライブ カウンター。
- 更新チェックでは、新しいバージョンのみが報告されます。それ自体は何もダウンロードまたはインストールされません。

## 制限

- ワークショップやコミュニティ ブラウザはありません。セットアップの共有とは、エクスポートされたセットアップ ファイルと一緒にメディア ファイルを送信することを意味します。
- アプリタイプの Wallpaper Engine プロジェクトは実行されません。 Web プロジェクトとシーン プロジェクトはそうします。
- Windows 11 x64 で構築およびテストされました。 Windows 10 では、スタジオはソリッドの外観に戻り、実際の Windows 10 ハードウェアではまだ実行されていません。

<a id="under-the-hood"></a>
## 内部の仕組み

<details>
<summary><b>キーボード</b></summary>

| キー | アクション |
|---|---|
| <kbd>Win</kbd>+<kbd>T</kbd> | どこからでも壁紙セレクター。 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd>は、別のアプリがWin+Tを所有している場合にも機能します |
| <kbd>Ctrl</kbd>+<kbd>K</kbd>、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd>または<kbd>F1</kbd> | コマンドパレット（壁紙とスタジオコマンド） |
| <kbd>/</kbd> | ライブラリ検索に焦点を当てます (テキストフィールドの外側) |
| <kbd>Space</kbd> | 再生中の壁紙を一時停止または再開します (テキストフィールドの外) |
| <kbd>Esc</kbd> | パレット、メニュー、またはダイアログを閉じ、検索フィールドをクリアします。 |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>Enter</kbd> | コマンドパレットで移動して選択する |

</details>

<details>
<summary><b>プロジェクト レイアウト</b></summary>

| パス | 保持しているもの |
|---|---|
| `src/` | スタジオ: GPUI ウィンドウ (`studio.rs`)、ページとコントロール (`ui/`)、12 の UI 変換 (`i18n.rs`、`i18n/`)、`look.json` リーダー、エンジン クライアント |
| `vendor/litewall/` | エンジン: `runtime/` コントローラー、`core/` 共有ルール (フィット、一時停止、プレイリスト、ウィジェット)、`win/` デスクトップ ホストおよびプローブ、`media/` Media Foundation デコーダーおよび D3D11 プレゼンター |
| `vendor/frame-rust/` | シーンとウェブ壁紙用のベンダー提供クレート: `scene`、`render`、`script`、`audio`、`pkg`、`web` |
| `tools/`、`installer/` | `package_addon.py` はリリース zip をビルドします。 `make_installer.py` および `rustywallpaper.iss` はセットアップ exe をビルドします |
| `release/identity.json` | エンジンにコンパイルされたリポジトリと更新チェック URL |

</details>

<details>
<summary><b>環境変数</b></summary>

| 変数 | 効果 |
|---|---|
| `RUSTYFILES_LOOK` | 従うべき `look.json` のパス。 rustyfiles はアドオンの起動時に設定します。 |
| `RUSTYWALLPAPER_ENGINE` | スタジオが起動するエンジン実行ファイルのパス (デフォルト: スタジオ実行ファイルの横) |
| `RW_PAGE` | スタジオが開くページ: `0` インストール済み、`1` プレイリスト、`2` 設定、`3` パフォーマンス |
| `RW_DEBUG` | デバッグ ログ: エンジンからのフレームごとのタイミングと `studio.log` の追加行 |
| `RUST_LOG` | スタジオ用ログフィルター（`off`、`error`、`warn`、`info`、`debug`、`trace`） |
| `RUSTYFILES_GLASS_STATS` | HyperGlass 統計行 (デバッグログもオンにします) |
| `RW_STUDIO_ALLOW_MULTI` | 2 番目のスタジオ プロセスを許可する |

</details>

<details>
<summary><b>作り方</b></summary>

スタジオは gpui-kit を介して GPUI で描画された Rust プログラムです。エンジンは別の Rust プログラムであり、スタジオが起動してローカル パイプ経由で駆動します。 GitHub アクションは両方のバイナリをビルドし、プッシュごとにコア テストと Web ホスト テストを実行します。タグは zip とインストーラーを構築し、リリースに添付します。

ベンチマークは、上記の 1 台のマシンで測定された実行です。 frame-rust 行は、同じボックス上の frame-rust 独自の `frame-tools` バイナリから取得されます。ベンチマーク ノートに記載されているように、Wallpaper Engine の行は frame-rust の README から引用されています。

</details>

## 状態

0.5.2 が現在のリリースです。 Windows 11 x64 で構築およびテスト済み。 Windows 10 では、スタジオはソリッド ウィンドウに戻りますが、Windows 10 ハードウェアではまだ実行されていません。バグレポートやプルリクエストは大歓迎です。

<a id="build"></a>
## ビルド

```
cargo build --release
```

`rustywallpaper.exe`（スタジオ、ルートパッケージ）と `rustywallpaper-engine.exe`（`litewall-runtime`）ができます。`python tools/make_installer.py --version 0.5.2` でこの 2 つからセットアップ exe を作り（Inno Setup 6 が必要）、`python tools/package_addon.py` で zip を作ります。`--selector`、`--resident`、`--export-setup`、`--import-setup` はスタジオのフラグです。`rustywallpaper-engine.exe --status` はビルドと状態を出力し、`--help` はエンジンのコマンドを一覧します。

## コミュニティ

質問、アイデア、または自慢する価値のある壁紙: [Discord に参加](https://discord.gg/wj9ycNgHV6)。

自分で何かを変えたいですか？ [CONTRIBUTING.md](CONTRIBUTING.md) には、ビルド、テスト、プル リクエスト ルールが含まれています。 AI コーディング エージェントを使用していますか?まず [AGENTS.md](AGENTS.md) を指定します。

## 謝辞

[RustyFiles](https://github.com/gelenmedya/rustyfiles) パレット、HyperGlass ウォッシュ、`look.json` ルールなどの外観を設定します。 Zed エディターの [GPUI](https://gpui.rs) がスタジオを描画し、[gpui-kit](https://github.com/longbridge/gpui-kit) がそのコントロールを提供します。 [frame-rust](https://github.com/aliumutidiz/frame-rust) から販売されているクレートには、シーン、SceneScript、シーン オーディオ、`.pkg` 読み取り、wgpu レンダラー、および Web 壁紙が追加されます。彼らのライセンスは`THIRD_PARTY_NOTICES.md`にあります。 [windows-rs](https://github.com/microsoft/windows-rs) およびロックファイルにリストされている他のクレートを使用して構築されています。

## ライセンス

MIT。`LICENSE` を参照してください。移植したクレートとそのライセンスは `THIRD_PARTY_NOTICES.md` にあります。
