<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <b>繁體中文</b> ·
  <a href="README.ja.md">日本語</a> ·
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
  <b>Windows 10 和 11 的動態壁紙，在 Rust 中從頭開始建造。</b><br>
  桌面圖示背後的影片、靜態圖像、GIF、網頁和 Wallpaper Engine 場景。<br>
  每個顯示器都有一個工作室，31 個桌面小部件，並且可以即時查看引擎正在做什麼。
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>272 MB</h3> 用於在三台顯示器上播放 4K 視訊的專用記憶體<br><sub>frame-rust 2.3.3：1,877 MB</sub></td>
    <td align="center" width="25%"><h3>31</h3>桌上型小工具<br><sub>時脈、世界時間、等化器、系統統計</sub></td>
    <td align="center" width="25%"><h3>12</h3>工作室語言<br><sub>土耳其語、德語、印地語、馬拉雅拉姆語、古吉拉特語等</sub></td>
    <td align="center" width="25%"><h3>5</h3>桌布種類<br><sub>影片、圖片、GIF、網頁、場景</sub></td>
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
  <a href="#install"><b>安裝</b></a> ·
  <a href="#what-it-does"><b>它能做什麼</b></a> ·
  <a href="#screenshots"><b>截圖</b></a> ·
  <a href="#benchmarks"><b>效能測試</b></a> ·
  <a href="#under-the-hood"><b>底層實作</b></a> ·
  <a href="#build"><b>建置</b></a>
</p>

<a id="install"></a>
## 安裝

> **需要：** Windows 10（2004 年版或更高版本）或 Windows 11、x64 和 Direct3D 11 GPU。網頁桌布使用WebView2。

從 [v0.5.2 版本](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.2) 下載：

| [安裝程式](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-setup-x64.exe) | [壓縮檔](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-x64.zip) |
|---|---|
| `rustywallpaper-0.5.2-setup-x64.exe` | `rustywallpaper-0.5.2-x64.zip` |
| 每位使用者安裝到 `%LOCALAPPDATA%\Programs\RustyWallpaper`、開始功能表捷徑、選用桌面圖示和解除安裝項目。沒有管理員權限。 | 解壓縮到任意位置並執行 `rustywallpaper.exe`。將 `rustywallpaper.exe` 和`rustywallpaper-engine.exe`放在一起；工作室自行啟動引擎。 |

> `%LOCALAPPDATA%\RustyWallpaper` 中的庫和設定在卸載後仍然有效。二進位檔案沒有代碼簽名，因此 SmartScreen 可能會詢問一次。

## 亮點

| 壁紙和場景 | 螢幕與播放清單 | 播放控制 |
|---|---|---|
| 影片、靜態圖像、GIF、網頁和 Wallpaper Engine 場景盡在一個庫中。在資源管理器後面和 rustyfiles 的 shell 模式下工作。 | 隨時隨地在 <kbd>Win</kbd>+<kbd>T</kbd> 上提供每顯示器桌布和播放清單、複製和跨度佈局、監視器地圖和桌布選擇器。 | 31 個桌面小部件、4 種適合模式、過渡、速度、音訊、幀上限、暫停規則、日/夜壁紙和強調色。 |

- **顯示狀態的工作室。 ** 標題列藥丸顯示哪個壁紙處於活動狀態以及為何暫停。將其懸停以查看每個顯示。
- **鍵盤。 ** <kbd>Ctrl</kbd>+<kbd>K</kbd>、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> 或 <kbd>F1</kbd> 開啟指令面板；<kbd>Win</kbd>+<kbd>T</kbd> 開啟全螢幕桌布選擇器。
- **包含真實資料的效能頁面。 ** 即時引擎 CPU（佔一個核心的百分比）、記憶體、當前速率、解碼器計數和正常運行時間，以及一分鐘追蹤和該 PC 可以處理的預設。
- **針對重影片的較輕副本。 ** 製作較小的 ffmpeg 副本，在原始版本的位置播放它並保持原始版本不變。
- **真正可編輯的場景。 ** Wallpaper Engine `.pkg` 場景與其圖層、效果、粒子和腳本一起運作；場景的使用者屬性在檢查器中編輯。
- **4K 影片上的記憶體。 ** 三台顯示器上的 4K 視訊使用 272–273 MB 專用內存，而 frame-rust 的 libmpv 管道則使用 1,877 MB；請參閱[基準](#benchmarks)。
- **更多控制。 ** 自動暫停規則、電池和遠端會話規則、日/夜時間表、播放清單隨機播放和循環、匯出和匯入設定檔。

<a id="screenshots"></a>
## 截圖

| 小工具 | 螢幕 |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets page: active desktop widgets and live previews" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Displays page: monitor map and per-display wallpaper cards" width="100%"> |
| **31 個小工具：** 時鐘、世界時間、均衡器卡、佈局編輯器和即時預覽。 | **每台螢幕分開設定：** 規劃版面、為每台螢幕指派桌布，再把桌布拖到地圖上。 |
| **偏好設定** | **效能** |
| <img src="docs/screenshots/studio-preferences.png" alt="Preferences page: appearance, playback and lighter copies" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Performance page: live engine trend and playback presets" width="100%"> |
| 強調色、字體、文字大小、動畫、過渡、播放和更輕的副本。 | 即時 CPU 和記憶體軌跡、品質預設、影格率、渲染大小和品質調節。 |

<a id="what-it-does"></a>
## 它能做什麼

- **選擇壁紙。 ** 影片、靜態圖像、GIF、網頁和 Wallpaper Engine `.pkg` 場景。使用 **+ 新增** 新增它們或將檔案或資料夾拖放到視窗上；它們會留在`%LOCALAPPDATA%\RustyWallpaper\library`。
- **應用並排列。 **使用**應用**將選定的壁紙放在螢幕上。每個顯示器都可以有自己的壁紙或播放列表，也有**克隆**和**跨度**模式。
- **調整播放。 ** 適合、填充、拉伸和居中；播放速度；交叉淡入淡出或圓形顯示過渡；五種視覺調整；聲音的;幀速率上限；暫停規則；白天/夜晚壁紙；強調色。
- **使用小部件。 ** 31 個桌面小部件，包括時鐘、世界時間和均衡器。選擇共用佈局或桌布自己的佈局，然後編輯小工具的預覽和位置。
- **從鍵盤控制。 ** <kbd>Ctrl</kbd>+<kbd>K</kbd>、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> 或 <kbd>F1</kbd> 開啟指令面板：輸入桌布名稱並按 <kbd>Enter</kbd> 套用它，或選擇工作室指令，例如 **前往首選項** 或 **靜音/取消靜音聲音**。 <kbd>Win</kbd>+<kbd>T</kbd> 在任何地方開啟壁紙選擇器。
- **性能。 ** 該頁面將開啟一個即時成本卡：最後一分鐘的引擎 CPU（一個核心的百分比）、當前速率、記憶體、解碼器和正常運行時間，以及該 PC 支援的品質預設。
- **較輕的副本。 ** 為超大影片製作較輕的 ffmpeg 副本並播放。
- **撤銷錯誤。 ** 刪除或清除播放清單、刪除播放清單項目和重設預設值會留下六秒鐘的撤銷提示。
- **保持設定便攜。 ** 指派桌布、儲存播放清單、匯出設定檔並將其匯入到另一台電腦上。更新檢查僅報告較新的版本；沒有任何內容會自行下載或安裝。

<details>
<summary><b>每個功能細節</b></summary>

**壁紙。 ** 影片檔案、靜態影像和 GIF；網頁（`.html` 或具有 `web` 類型的 `project.json` 的資料夾）；Wallpaper Engine 場景（`.pkg` 檔案或場景資料夾）。圖書館中的每個條目都帶有一個徽章，並在懸停時顯示其大小。

**顯示器和播放清單。 ** 每個顯示器都有自己的壁紙或播放清單； **克隆**用一張壁紙填充每個顯示器，而**跨度**則在它們之間延伸一張壁紙。顯示頁面可對應每個顯示器並列出壁紙卡；將一張卡片拖到顯示器上即可為其設定桌布。播放清單依序播放或隨機播放。

**播放。 ** 適合模式填充、適合、拉伸和居中；速度;交叉淡入淡出或圓形顯示過渡及其長度；五種視覺調整（亮度、對比度、飽和度、色調、銳度）；音量和靜音；幀速率上限；全螢幕應用程式、聚焦應用程式、覆蓋顯示器、電池電量、遠端會話和日/夜時間表的暫停規則。

**小部件。 ** 31 個桌面小部件，包括時鐘、世界時間、均衡器和系統統計資料。選擇共享佈局或壁紙自己的佈局，使用編輯器旁邊的即時預覽編輯所選小部件的屬性，拖曳其位置並將其鎖定到位。

**性能。 ** 即時成本卡顯示引擎 CPU 在最後一分鐘內每 2 秒採樣一次的一個核心的份額、專用記憶體與這台 PC 的總速率、當前速率、解碼器計數、正常運行時間以及這台 PC 層支援的品質預設。

**命令面板。 ** <kbd>Ctrl</kbd>+<kbd>K</kbd>、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> 或 <kbd>F1</kbd> 開啟它。鍵入以過濾桌布和命令：每頁、套用、暫停、靜音、恢復桌面、刷新庫、庫資料夾、新增桌布、適合模式、動畫設定和重置首選項。方向鍵移動，<kbd>Enter</kbd> 運行該行，<kbd>Esc</kbd> 關閉。

**較輕的副本。 ** 使用預設或自訂設定製作超大影片的較小 ffmpeg 副本，取代原始檔案播放並保持原始檔案不變。編碼在一半的核心上以低於正常的優先級運行，並在被詢問時首先詢問。

**場景和 Web。 ** 選定的場景或 Web 項目在檢查器中列出其 `project.json` 屬性（開關、選擇、文字、顏色、滑桿）。編輯內容儲存在 `web-props.json` 中並傳送到引擎。網頁和場景桌布會在視窗覆蓋時暫停。

**設定檔。 ** 將寫入設定、小工具設定檔、播放清單、收藏夾和庫清單匯出到 JSON 檔案；匯入將它們載入回來並報告遺失的媒體。

**診斷。 ** `studio.log`、`crash.log` 和 `glass.log` 位於 `%LOCALAPPDATA%\RustyWallpaper` 中；首選項有**開啟日誌資料夾**，儲存庫包含錯誤和功能問題表單。

</details>

### 0.5.2 中的新增功能

- 整個工作室支援 12 種語言：土耳其語、德語、西班牙語、法語、巴西葡萄牙語、俄語、簡體中文和繁體中文、日語、印地語、馬拉雅拉姆語和古吉拉特語。它遵循`look.json`的`language`，然後是`--lang`，然後是Windows；未知的語言回歸到英語。
- 工作室遵循 rustyfiles 的 `look.json`：主題和顏色、口音、字體和文字大小、語言、視窗材料和 HyperGlass。如果沒有文件，它仍然會讀取較舊的 RustyFiles `settings.toml`。支援 Windows 10 2004 及更新版本，具有 Mica 不可用的實心視窗。
- 當視窗覆蓋網頁和場景壁紙時，它們會暫停，並且完全覆蓋的輸出不會前進任何幀。一個渲染器中的可見監視器共用一個解碼和一個進階。
- 選定的玻璃標籤具有更清晰的鏡片，並且在窗口最大化時平放。
- 較輕的副本在一半核心上以低於正常的優先順序進行編碼，並且在詢問時在製作副本之前會出現確認訊息。
- 即時成本報告引擎自己的 CPU 和私有記憶體作為該 PC 的份額，以及總 RAM 和核心數。
- 診斷：`studio.log`、`crash.log` 和 `glass.log`、開啟日誌資料夾按鈕以及 GitHub 錯誤和功能表單。
- Windows 10 經典 shell 偵測已修復，因此遺失 DefView 的 Progman 仍算是 shell。
- 自述文件有一個新的首頁，其中包含徽標、螢幕截圖和亮點，並翻譯成所有 12 種語言。

### 0.5.1 的新內容

- 標題欄藥丸說明壁紙暫停的原因（「已暫停·在此顯示器上全螢幕」、「已暫停·按應用程式規則暫停」）並列出懸停時的每個顯示器。
- 庫圖塊附有一種徽章（影片、場景、Web、GIF、圖像），滑鼠懸停時顯示檔案大小。
- **Ctrl+K** 開啟 **Ctrl+Shift+P** 旁邊的指令面板；輸入桌布的名稱會將其列出，然後按 Enter 鍵套用它。新增轉到顯示和靜音/取消靜音聲音。
- 刪除或清除播放清單、刪除播放清單項目和重設預設值會留下一個帶有撤銷功能的吐司六秒鐘。
- 在「顯示」頁面上，地圖上方的桌布卡可拖曳：將桌布拖曳到監視器上即可顯示。
- 效能透過即時成本卡開啟：引擎自己的 CPU 每 2 秒採樣一次，作為最後一分鐘的條形軌跡，並且只需單擊即可實現該 PC 層支援的品質預設。
- 一個空的圖書館會讓人掉落而不是一片空白。

<a id="benchmarks"></a>
## 效能測試

測量時間為 2026 年 12 月 23 日，在此機器上：**i7-7700K、GTX 1080、16 GB RAM、三個跨度為 5040×1920 的顯示器**。每次運行在 10 秒採樣之前穩定。 CPU是一個核心的份額；記憶體是私有位元組。

| 工作負載（三路輸出） | RustyWallpaper CPU | RustyWallpaper 私有記憶體 MB | frame-rust 2.3.3 CPU | frame-rust 私有記憶體 MB |
|---|--:|--:|--:|--:|
| 4K 影片 | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| 動畫 2 層 `.pkg` 場景 | 4.2 / 5.1% | 163 | 1.4 / 1.6% | 149 |
| 靜態 2 層 `.pkg` 場景 | 1.2 / 1.2% | 156 | 0.0 / 0.3% | 145 |

- 每項各跑兩次。frame-rust 的影片那一列用的是它內建的 `libmpv-2.dll`（libmpv 2.7），後端 `gpu-next-zero-copy`，三路輸出全部硬體解碼：16.9% 和 1877 MB 私有記憶體，本程式是 12.0-12.4% 和 272-273 MB。
- 兩者都在第一幀後停放靜止場景：一次繪製、GPU 空閒、修剪工作集，然後什麼都不做，直到發生變化。 frame-tools 等待事件；該引擎每秒喚醒兩次以進行查看。

<details>
<summary><b>每次測量以及測量方法</b></summary>

相同的場景，針對私有記憶體的工作集（30 fps，3 個輸出）：

| 程式 | 工作集 MB | 私有記憶體 MB |
|---|---|---|
| RustyWallpaper 引擎，動態 `.pkg` | 112 | 163 |
| RustyWallpaper 引擎，靜態 `.pkg` | 11 / 13 | 156 |
| frame-rust 2.3.3 `frame-tools run-scene`，動態 `.pkg` | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`，靜態 `.pkg` | 2 / 4 | 145 |

真實的 Wallpaper Engine 場景：「Stray Feline」（研討會 3085606089：13 層、2 個效果、2 個粒子系統、1 個木偶、8 個腳本），30 fps，70 s 穩定，然後 5 個 8 s 的樣本，中位數（範圍）：

| 程式 | 螢幕（解析度） | CPU（單核百分比） | 工作集 MB | 私有記憶體 MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| RustyWallpaper 引擎 | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| RustyWallpaper 引擎 | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- 兩者預設涵蓋所有螢幕。單螢幕那幾列用的是各自的設定：frame-rust 用 `--monitor`，本引擎用 `behavior.only_output` = `"primary"`（工作室的單輸出選項，也接受螢幕的穩定識別）。名稱對不上時退回全部輸出。frame-tools 以 `--fps 30 --no-pause --mute` 執行，本引擎用預設的 30 fps。
- 確定的等待對於工作集很重要：該引擎在啟動後會對其進行調整，然後每 60 秒進行一次調整，因此啟動後 12 秒採集的樣本會讀取其預調整工作集（三個顯示器上為 191-195 MB），而不是其穩定的 37-40 MB。
- CPU範圍寬且重疊；兩個引擎之間的間隙位於該場景的運作範圍內。私有記憶體關閉：在新場景的第一幀之後，該引擎收集其腳本垃圾並修剪工作集（如 frame-tools 在載入時所做的那樣）。這將三顯示器的數字從 299-301 MB 移動到 290-294 MB，而 frame-tools 為 289-294 MB；單顯數字沒有移動（前後259），因此將三顯增益視為較小。一台顯示器：260 MB，而 frame-tools 為 254。
- Wallpaper Engine 本身（`wallpaper64.exe`）這裡沒有安裝，所以它的數據無法量測。frame-rust 的 README 把同一個場景放在另一台機器 Ryzen 9 8945H / Radeon 780M、1080p30 上：frame-rust 是 44.9 MB 工作集 / 226.0 MB 私有記憶體，Wallpaper Engine 是 202.3 / 308.6 MB。

</details>

## 使用

- **使用 **+ 新增** 新增桌布** 或透過將檔案或資料夾拖曳到視窗上。
- **應用**將選定的壁紙顯示在螢幕上。每個顯示器都可以有自己的壁紙或播放清單；克隆和跨度模式也可以使用。
- <kbd>Win</kbd>+<kbd>T</kbd> 從任何地方開啟全螢幕桌布選擇器。托盤圖示將工作室帶回來。
- **首選項：**交叉淡入淡出或圓形顯示過渡、速度、適合度、五種視覺調整、音訊、fps 上限和暫停規則、日/夜壁紙、強調色、啟動和更新檢查。
- **附加：** 31 個桌面小部件、在檢查器中編輯的場景用戶屬性、用於超大視頻的 ffmpeg"輕型"副本、質量預設和性能頁面上的實時計數器。
- 更新檢查僅報告較新的版本；沒有任何內容會自行下載或安裝。

## 限制

- 沒有研討會或社群瀏覽器；分享設定意味著發送帶有匯出的設定檔的媒體檔案。
- App類型的Wallpaper Engine專案無法運作； Web 和場景專案都可以。
- 在 Windows 11 x64 上建置並測試。在 Windows 10 上，工作室退回到 Solid 外觀，並且尚未在真正的 Windows 10 硬體上運行。

<a id="under-the-hood"></a>
## 底層實作

<details>
<summary><b>鍵盤</b></summary>

| 按鍵 | 行動 |
|---|---|
| <kbd>Win</kbd>+<kbd>T</kbd> | 壁紙選擇器，隨時隨地；當另一個應用程式擁有 Win+T 時，<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> 也可以工作 |
| <kbd>Ctrl</kbd>+<kbd>K</kbd>、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> 或 <kbd>F1</kbd> | 命令調色板（壁紙和工作室命令） |
| <kbd>/</kbd> | 集中庫搜尋（在文字欄位之外） |
| <kbd>Space</kbd> | 暫停或恢復播放壁紙（在文字欄位之外） |
| <kbd>Esc</kbd> | 關閉調色板、選單或對話框，並清除搜尋字段 |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>Enter</kbd> | 在命令面板中移動並選擇 |

</details>

<details>
<summary><b>專案佈局</b></summary>

| 小路 | 它包含什麼 |
|---|---|
| `src/` | 工作室：GPUI 視窗 (`studio.rs`)、頁面和控制 (`ui/`)、12 個 UI 翻譯（`i18n.rs`、`i18n/`）、`look.json` 讀取器和引擎用戶端 |
| `vendor/litewall/` | 引擎：`runtime/` 控制器、`core/` 共用規則（適用、暫停、播放清單、小工具）、`win/` 桌上型主機和探針、`media/` Media Foundation 解碼器和 D3D11 示範器 |
| `vendor/frame-rust/` | 場景與網頁桌布的供應箱：`scene`、`render`、`script`、`audio`、`pkg`、`web` |
| `tools/`、`installer/` | `package_addon.py` 建置發布 zip; `make_installer.py` 和 `rustywallpaper.iss` 建置安裝 exe |
| `release/identity.json` | 儲存庫和更新檢查 URL 編譯到引擎中 |

</details>

<details>
<summary><b>環境變數</b></summary>

| 多變的 | 影響 |
|---|---|
| `RUSTYFILES_LOOK` | `look.json` 要遵循的路徑； rustyfiles 在啟動附加元件時設定它 |
| `RUSTYWALLPAPER_ENGINE` | studio啟動的引擎exe的路徑（預設：在studio exe旁邊） |
| `RW_PAGE` | 工作室開啟的頁面：`0` 已安裝、`1` 播放清單、`2` 首選項、`3` 效能 |
| `RW_DEBUG` | 偵錯日誌記錄：來自引擎的每幀計時和 `studio.log` 中的額外行 |
| `RUST_LOG` | 工作室的日誌過濾器（`off`、`error`、`warn`、`info`、`debug`、`trace`） |
| `RUSTYFILES_GLASS_STATS` | HyperGlass 統計行（也開啟調試日誌記錄） |
| `RW_STUDIO_ALLOW_MULTI` | 允許第二個工作室進程 |

</details>

<details>
<summary><b>製作方法</b></summary>

studio是一個透過gpui-kit用GPUI繪製的Rust程式。該引擎是一個獨立的 Rust 程序，工作室啟動並透過本地管道驅動。 GitHub Actions 建立兩個二進位檔案並在每次推送時執行核心測試和 Web 主機測試；標籤建立 zip 和安裝程式並將它們附加到版本中。

基準測試是在上述一台機器上執行測量的。 frame-rust 行來自同一盒子上 frame-rust 自己的 `frame-tools` 二進位檔案；正如基準說明所述，Wallpaper Engine 行引用自 frame-rust 的自述文件。

</details>

## 狀態

0.5.2 是當前版本。在 Windows 11 x64 上建置並測試；在 Windows 10 上，工作室退回到實心窗口，並且尚未在 Windows 10 硬體上運行。歡迎錯誤回報和拉取請求。

<a id="build"></a>
## 建置

```
cargo build --release
```

產出 `rustywallpaper.exe`（工作室，根套件）和 `rustywallpaper-engine.exe`（`litewall-runtime`）。`python tools/make_installer.py --version 0.5.2` 用這兩個檔案產生安裝程式（需要 Inno Setup 6）；`python tools/package_addon.py` 產生壓縮檔。`--selector`、`--resident`、`--export-setup` 和 `--import-setup` 是工作室的參數；`rustywallpaper-engine.exe --status` 列印版本和狀態，`--help` 列出引擎的命令。

## 社群

問題、想法或值得炫耀的壁紙：[加入 Discord](https://discord.gg/wj9ycNgHV6)。

想自己改變一些事情嗎？ [CONTRIBUTING.md](CONTRIBUTING.md) 包含建置、測試和拉取請求規則。使用人工智慧編碼代理？首先將其指向 [AGENTS.md](AGENTS.md)。

## 致謝

[RustyFiles](https://github.com/gelenmedya/rustyfiles) 設定外觀：調色盤、HyperGlass 水洗和 `look.json` 規則。來自 Zed 編輯器的 [GPUI](https://gpui.rs) 繪製工作室，[gpui-kit](https://github.com/longbridge/gpui-kit) 提供其控制。來自 [frame-rust](https://github.com/aliumutidiz/frame-rust) 的供應箱添加了場景、SceneScript、場景音訊、`.pkg` 讀取、wgpu 渲染器和網頁桌布；他們的許可證位於 `THIRD_PARTY_NOTICES.md` 中。使用 [windows-rs](https://github.com/microsoft/windows-rs) 和鎖定檔案中列出的其他板條箱建置。

## 授權

MIT，見 `LICENSE`。移植的 crate 及其授權列在 `THIRD_PARTY_NOTICES.md`。
