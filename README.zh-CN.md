<p align="center">
  <a href="README.md">English</a> ·
  <b>简体中文</b> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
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
  <b>Windows 10 和 11 的动态壁纸，在 Rust 中从头开始构建。</b><br>
  桌面图标背后的视频、静态图像、GIF、网页和 Wallpaper Engine 场景。<br>
  每个显示器都有一个工作室，31 个桌面小部件，并且可以实时查看引擎正在做什么。
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>272 MB</h3> 用于在三台显示​​器上播放 4K 视频的专用内存<br><sub>frame-rust 2.3.3：1,877 MB</sub></td>
    <td align="center" width="25%"><h3>31</h3>桌面小部件<br><sub>时钟、世界时间、均衡器、系统统计</sub></td>
    <td align="center" width="25%"><h3>12</h3>工作室语言<br><sub>土耳其语、德语、印地语、马拉雅拉姆语、古吉拉特语等</sub></td>
    <td align="center" width="25%"><h3>5</h3>壁纸种类<br><sub>视频、图片、GIF、网页、场景</sub></td>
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
  <a href="#install"><b>安装</b></a> ·
  <a href="#what-it-does"><b>它能做什么</b></a> ·
  <a href="#screenshots"><b>截图</b></a> ·
  <a href="#benchmarks"><b>性能测试</b></a> ·
  <a href="#under-the-hood"><b>底层实现</b></a> ·
  <a href="#build"><b>构建</b></a>
</p>

<a id="install"></a>
## 安装

> **需要：** Windows 10（2004 版或更高版本）或 Windows 11、x64 和 Direct3D 11 GPU。网页壁纸使用WebView2。

从 [v0.5.2 版本](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.2) 下载：

| [安装程序](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-setup-x64.exe) | [压缩包](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-x64.zip) |
|---|---|
| `rustywallpaper-0.5.2-setup-x64.exe` | `rustywallpaper-0.5.2-x64.zip` |
| 每用户安装到 `%LOCALAPPDATA%\Programs\RustyWallpaper`、开始菜单快捷方式、可选桌面图标和卸载条目。没有管理员权限。 | 解压到任意位置并运行 `rustywallpaper.exe`。将 `rustywallpaper.exe` 和`rustywallpaper-engine.exe`放在一起；工作室自行启动引擎。 |

> `%LOCALAPPDATA%\RustyWallpaper` 中的库和设置在卸载后仍然有效。二进制文件没有代码签名，因此 SmartScreen 可能会询问一次。

## 亮点

| 壁纸和场景 | 显示器与播放列表 | 播放控制 |
|---|---|---|
| 视频、静态图像、GIF、网页和 Wallpaper Engine 场景尽在一个库中。在资源管理器后面和 rustyfiles 的 shell 模式下工作。 | 随时随地在 <kbd>Win</kbd>+<kbd>T</kbd> 上提供每显示器壁纸和播放列表、克隆和跨度布局、监视器地图和壁纸选择器。 | 31 个桌面小部件、4 种适合模式、过渡、速度、音频、帧上限、暂停规则、日/夜壁纸和强调色。 |

- **显示状态的工作室。** 标题栏药丸显示哪个壁纸处于活动状态以及为何暂停。将其悬停以查看每个显示。
- **键盘。** <kbd>Ctrl</kbd>+<kbd>K</kbd>、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> 或 <kbd>F1</kbd> 打开命令面板； <kbd>Win</kbd>+<kbd>T</kbd> 打开全屏壁纸选择器。
- **包含真实数据的性能页面。** 实时引擎 CPU（占一个核心的百分比）、内存、当前速率、解码器计数和正常运行时间，以及一分钟跟踪和该 PC 可以处理的预设。
- **针对重视频的较轻副本。** 制作较小的 ffmpeg 副本，在原始版本的位置播放它并保持原始版本不变。
- **真正可编辑的场景。** Wallpaper Engine `.pkg` 场景与其图层、效果、粒子和脚本一起运行；场景的用户属性在检查器中编辑。
- **4K 视频上的内存。** 三台显示器上的 4K 视频使用 272–273 MB 专用内存，而 frame-rust 的 libmpv 管道则使用 1,877 MB；请参阅[基准](#benchmarks)。
- **更多控制。** 自动暂停规则、电池和远程会话规则、日/夜时间表、播放列表随机播放和循环、导出和导入设置文件。

<a id="screenshots"></a>
## 截图

| 小部件 | 显示器 |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets page: active desktop widgets and live previews" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Displays page: monitor map and per-display wallpaper cards" width="100%"> |
| **31 个小部件：** 时钟、世界时间、均衡器卡、布局编辑器和实时预览。 | **每个显示器都有自己的：**映射布局，为每台显示器分配壁纸，再把壁纸拖到地图上。 |
| **偏好设置** | **性能** |
| <img src="docs/screenshots/studio-preferences.png" alt="Preferences page: appearance, playback and lighter copies" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Performance page: live engine trend and playback presets" width="100%"> |
| 强调色、字体、文本大小、动画、过渡、播放和更轻的副本。 | 实时 CPU 和内存轨迹、质量预设、帧率、渲染大小和质量调节。 |

<a id="what-it-does"></a>
## 它能做什么

- **选择壁纸。** 视频、静态图像、GIF、网页和 Wallpaper Engine `.pkg` 场景。使用 **+ 添加** 添加它们或将文件或文件夹拖放到窗口上；它们保存在`%LOCALAPPDATA%\RustyWallpaper\library`。
- **应用并排列。**使用**应用**将选定的壁纸放在屏幕上。每个显示器都可以有自己的壁纸或播放列表，也有**克隆**和**跨度**模式。
- **调整播放。** 适合、填充、拉伸和居中；播放速度；交叉淡入淡出或圆形显示过渡；五种视觉调整；声音的;帧速率上限；暂停规则；白天/夜晚壁纸；强调色。
- **使用小部件。** 31 个桌面小部件，包括时钟、世界时间和均衡器。选择共享布局或壁纸自己的布局，然后编辑小部件的预览和位置。
- **从键盘控制。** <kbd>Ctrl</kbd>+<kbd>K</kbd>、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> 或 <kbd>F1</kbd> 打开命令面板：输入壁纸名称并按 <kbd>Enter</kbd> 应用它，或选择工作室命令，例如 **转到首选项** 或 **静音/取消静音声音**。 <kbd>Win</kbd>+<kbd>T</kbd> 在任何地方打开壁纸选择器。
- **性能。** 该页面将打开一个实时成本卡：最后一分钟的引擎 CPU（一个核心的百分比）、当前速率、内存、解码器和正常运行时间，以及该 PC 支持的质量预设。
- **较轻的副本。** 为超大视频制作较轻的 ffmpeg 副本并播放。
- **撤消错误。** 删除或清除播放列表、删除播放列表项目和重置默认值会留下六秒的撤消提示。
- **保持设置便携。** 分配壁纸、保存播放列表、导出设置文件并将其导入到另一台电脑上。更新检查仅报告较新的版本；没有任何内容会自行下载或安装。

<details>
<summary><b>每个功能细节</b></summary>

**壁纸。** 视频文件、静态图像和 GIF；网页（`.html` 或具有 `web` 类型的 `project.json` 的文件夹）； Wallpaper Engine 场景（`.pkg` 存档或场景文件夹）。图书馆中的每个条目都带有一个徽章，并在悬停时显示其大小。

**显示器和播放列表。** 每个显示器都有自己的壁纸或播放列表； **克隆**用一张壁纸填充每个显示器，而**跨度**则在它们之间延伸一张壁纸。显示页面映射每个显示器并列出壁纸卡；将一张卡片拖到显示器上即可为其设置壁纸。播放列表按顺序播放或随机播放。

**播放。** 适合模式填充、适合、拉伸和居中；速度;交叉淡入淡出或圆形显示过渡及其长度；五种视觉调整（亮度、对比度、饱和度、色调、锐度）；音量和静音；帧速率上限；全屏应用程序、聚焦应用程序、覆盖显示屏、电池电量、远程会话和日/夜时间表的暂停规则。

**小部件。** 31 个桌面小部件，包括时钟、世界时间、均衡器和系统统计数据。选择共享布局或壁纸自己的布局，使用编辑器旁边的实时预览编辑所选小部件的属性，拖动其位置并将其锁定到位。

**性能。** 实时成本卡显示引擎 CPU 在最后一分钟内每 2 秒采样一次的一个核心的份额、专用内存与这台 PC 的总速率、当前速率、解码器计数、正常运行时间以及这台 PC 层支持的质量预设。

**命令面板。** <kbd>Ctrl</kbd>+<kbd>K</kbd>、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> 或 <kbd>F1</kbd> 打开它。键入以过滤壁纸和命令：每页、应用、暂停、静音、恢复桌面、刷新库、库文件夹、添加壁纸、适合模式、动画设置和重置首选项。方向键移动，<kbd>Enter</kbd> 运行该行，<kbd>Esc</kbd> 关闭。

**较轻的副本。** 使用预设或自定义设置制作超大视频的较小 ffmpeg 副本，代替原始文件播放并保持原始文件不变。编码在一半的核心上以低于正常的优先级运行，并在被询问时首先询问。

**场景和 Web。** 选定的场景或 Web 项目在检查器中列出其 `project.json` 属性（开关、选择、文本、颜色、滑块）。编辑内容保存在 `web-props.json` 中并发送到引擎。网页和场景壁纸会在窗口覆盖时暂停。

**设置文件。** 将写入设置、小部件配置文件、播放列表、收藏夹和库列表导出到一个 JSON 文件；导入将它们加载回来并报告丢失的媒体。

**诊断。** `studio.log`、`crash.log` 和 `glass.log` 位于 `%LOCALAPPDATA%\RustyWallpaper` 中；首选项有**打开日志文件夹**，存储库包含错误和功能问题表单。

</details>

### 0.5.2 中的新增功能

- 整个工作室支持 12 种语言：土耳其语、德语、西班牙语、法语、巴西葡萄牙语、俄语、简体中文和繁体中文、日语、印地语、马拉雅拉姆语和古吉拉特语。它遵循`look.json`的`language`，然后是`--lang`，然后是Windows；未知的语言回归到英语。
- 工作室遵循 rustyfiles 的 `look.json`：主题和颜色、口音、字体和文本大小、语言、窗口材料和 HyperGlass。如果没有文件，它仍然会读取较旧的 RustyFiles `settings.toml`。支持 Windows 10 2004 及更新版本，具有 Mica 不可用的实心窗口。
- 当窗口覆盖网页和场景壁纸时，它们会暂停，并且完全覆盖的输出不会前进任何帧。一个渲染器中的可见监视器共享一个解码和一个高级。
- 选定的玻璃标签具有更清晰的镜片，并且在窗口最大化时平放。
- 较轻的副本在一半核心上以低于正常的优先级进行编码，并且在询问时在制作副本之前会出现确认信息。
- 实时成本报告引擎自己的 CPU 和私有内存作为该 PC 的份额，以及总 RAM 和核心数量。
- 诊断：`studio.log`、`crash.log` 和 `glass.log`、打开日志文件夹按钮以及 GitHub 错误和功能表单。
- Windows 10 经典 shell 检测已修复，因此丢失 DefView 的 Progman 仍算作 shell。
- 自述文件有一个新的首页，其中包含徽标、屏幕截图和亮点，并翻译成所有 12 种语言。

### 0.5.1 的新内容

- 标题栏药丸说明壁纸暂停的原因（"已暂停·在此显示器上全屏"、"已暂停·按应用程序规则暂停"）并列出悬停时的每个显示器。
- 库图块带有一种徽章（视频、场景、Web、GIF、图像），鼠标悬停时显示文件大小。
- **Ctrl+K** 打开 **Ctrl+Shift+P** 旁边的命令面板；输入壁纸的名称会将其列出，然后按 Enter 键应用它。添加转到显示和静音/取消静音声音。
- 删除或清除播放列表、删除播放列表项目和重置默认值会留下一个带有撤消功能的吐司六秒钟。
- 在"显示"页面上，地图上方的壁纸卡可拖动：将壁纸拖放到监视器上即可显示。
- 性能通过实时成本卡打开：引擎自己的 CPU 每 2 秒采样一次，作为最后一分钟的条形轨迹，并且只需单击一下即可实现该 PC 层支持的质量预设。
- 一个空的图书馆会让人掉落而不是一片空白。

<a id="benchmarks"></a>
## 性能测试

测量时间为 2026 年 12 月 25 日，在此机器上：**i7-7700K、GTX 1080、16 GB RAM、三个跨度为 5040×1920 的显示器**。每次运行在 10 秒采样之前稳定。 CPU是一个核心的份额；内存是私有字节。

| 工作负载（三路输出） | RustyWallpaper CPU | RustyWallpaper 私有内存 MB | frame-rust 2.3.3 CPU | frame-rust 私有内存 MB |
|---|--:|--:|--:|--:|
| 4K 视频 | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| 动画 2 层 `.pkg` 场景 | 2.7 / 2.7% | 157 | 1.4 / 1.6% | 149 |
| 静态 2 层 `.pkg` 场景 | 0.4 / 0.6% | 147 | 0.0 / 0.3% | 145 |

- 每项各跑两次。frame-rust 的视频那一行用的是它自带的 `libmpv-2.dll`（libmpv 2.7），后端 `gpu-next-zero-copy`，三路输出全部硬件解码：16.9% 和 1877 MB 私有内存，本程序是 12.0-12.4% 和 272-273 MB。
- 两者都在第一帧后停放静止场景：一次绘制、GPU 空闲、修剪工作集，然后什么都不做，直到发生变化。 frame-tools 等待事件；该引擎每秒唤醒两次以进行查看。

<details>
<summary><b>每次测量以及测量方法</b></summary>

相同的场景，针对私有内存的工作集（30 fps，3 个输出）：

| 程序 | 工作集 MB | 私有内存 MB |
|---|---|---|
| RustyWallpaper 引擎，动态 `.pkg` | 19 / 20 | 157 |
| RustyWallpaper 引擎，静态 `.pkg` | 4.6 | 147 |
| frame-rust 2.3.3 `frame-tools run-scene`，动态 `.pkg` | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`，静态 `.pkg` | 2 / 4 | 145 |

真实的 Wallpaper Engine 场景："Stray Feline"（研讨会 3085606089：13 层、2 个效果、2 个粒子系统、1 个木偶、8 个脚本），30 fps，70 s 稳定，然后 5 个 8 s 的样本，中值（范围）：

| 程序 | 显示器（分辨率） | CPU（单核百分比） | 工作集 MB | 私有内存 MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| RustyWallpaper 引擎 | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| RustyWallpaper 引擎 | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- 两者默认覆盖所有显示器。单显示器那几行用的是各自的设置：frame-rust 用 `--monitor`，本引擎用 `behavior.only_output` = `"primary"`（工作室的单输出选项，也接受显示器的稳定标识）。名字对不上时退回全部输出。frame-tools 用 `--fps 30 --no-pause --mute` 运行，本引擎用默认的 30 fps。
- 确定的等待对于工作集很重要：该引擎在启动后会对其进行调整，然后每 60 秒进行一次调整，因此启动后 12 秒采集的样本会读取其预调整工作集（三个显示器上为 191-195 MB），而不是其稳定的 37-40 MB。
- CPU范围宽且重叠；两个引擎之间的间隙位于该场景的运行范围内。私有内存关闭：在新场景的第一帧之后，该引擎收集其脚本垃圾并修剪工作集（如 frame-tools 在加载时所做的那样）。这将三显示器的数字从 299-301 MB 移动到 290-294 MB，而 frame-tools 为 289-294 MB；单显数字没有移动（前后259），因此将三显增益视为较小。一台显示器：260 MB，而 frame-tools 为 254。
- Wallpaper Engine 本身（`wallpaper64.exe`）这里没有安装，所以它的数据无法测量。frame-rust 的 README 把同一个场景放在另一台机器 Ryzen 9 8945H / Radeon 780M、1080p30 上：frame-rust 是 44.9 MB 工作集 / 226.0 MB 私有内存，Wallpaper Engine 是 202.3 / 308.6 MB。

</details>

## 使用

- **使用 **+ 添加** 添加壁纸** 或通过将文件或文件夹拖放到窗口上。
- **应用**将选定的壁纸显示在屏幕上。每个显示器都可以有自己的壁纸或播放列表；克隆和跨度模式也可以使用。
- <kbd>Win</kbd>+<kbd>T</kbd> 从任何地方打开全屏壁纸选择器。托盘图标将工作室带回来。
- **首选项：**交叉淡入淡出或圆形显示过渡、速度、适合度、五种视觉调整、音频、fps 上限和暂停规则、日/夜壁纸、强调色、启动和更新检查。
- **附加：** 31 个桌面小部件、在检查器中编辑的场景用户属性、用于超大视频的 ffmpeg"轻型"副本、质量预设和性能页面上的实时计数器。
- 更新检查仅报告较新的版本；没有任何内容会自行下载或安装。

## 限制

- 没有研讨会或社区浏览器；共享设置意味着发送带有导出的设置文件的媒体文件。
- App类型的Wallpaper Engine项目无法运行； Web 和场景项目都可以。
- 在 Windows 11 x64 上构建并测试。在 Windows 10 上，工作室退回到 Solid 外观，并且尚未在真正的 Windows 10 硬件上运行。

<a id="under-the-hood"></a>
## 底层实现

<details>
<summary><b>键盘</b></summary>

| 按键 | 行动 |
|---|---|
| <kbd>Win</kbd>+<kbd>T</kbd> | 壁纸选择器，随时随地；当另一个应用程序拥有 Win+T 时，<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> 也可以工作 |
| <kbd>Ctrl</kbd>+<kbd>K</kbd>、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> 或 <kbd>F1</kbd> | 命令调色板（壁纸和工作室命令） |
| <kbd>/</kbd> | 集中库搜索（在文本字段之外） |
| <kbd>Space</kbd> | 暂停或恢复播放壁纸（在文本字段之外） |
| <kbd>Esc</kbd> | 关闭调色板、菜单或对话框，并清除搜索字段 |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>Enter</kbd> | 在命令面板中移动并选择 |

</details>

<details>
<summary><b>项目布局</b></summary>

| 小路 | 它包含什么 |
|---|---|
| `src/` | 工作室：GPUI 窗口 (`studio.rs`)、页面和控件 (`ui/`)、12 个 UI 翻译（`i18n.rs`、`i18n/`）、`look.json` 阅读器和引擎客户端 |
| `vendor/litewall/` | 引擎：`runtime/` 控制器、`core/` 共享规则（适合、暂停、播放列表、小部件）、`win/` 桌面主机和探针、`media/` Media Foundation 解码器和 D3D11 演示器 |
| `vendor/frame-rust/` | 场景和网页壁纸的供应箱：`scene`、`render`、`script`、`audio`、`pkg`、`web` |
| `tools/`、`installer/` | `package_addon.py` 构建发布 zip； `make_installer.py` 和 `rustywallpaper.iss` 构建安装 exe |
| `release/identity.json` | 存储库和更新检查 URL 编译到引擎中 |

</details>

<details>
<summary><b>环境变量</b></summary>

| 多变的 | 影响 |
|---|---|
| `RUSTYFILES_LOOK` | `look.json` 要遵循的路径； rustyfiles 在启动附加组件时设置它 |
| `RUSTYWALLPAPER_ENGINE` | studio启动的引擎exe的路径（默认：在studio exe旁边） |
| `RW_PAGE` | 工作室打开的页面：`0` 已安装、`1` 播放列表、`2` 首选项、`3` 性能 |
| `RW_DEBUG` | 调试日志记录：来自引擎的每帧计时和 `studio.log` 中的额外行 |
| `RUST_LOG` | 工作室的日志过滤器（`off`、`error`、`warn`、`info`、`debug`、`trace`） |
| `RUSTYFILES_GLASS_STATS` | HyperGlass 统计行（还打开调试日志记录） |
| `RW_STUDIO_ALLOW_MULTI` | 允许第二个工作室进程 |

</details>

<details>
<summary><b>制作方法</b></summary>

studio是一个通过gpui-kit用GPUI绘制的Rust程序。该引擎是一个独立的 Rust 程序，工作室启动并通过本地管道驱动。 GitHub Actions 构建两个二进制文件并在每次推送时运行核心测试和 Web 主机测试；标签构建 zip 和安装程序并将它们附加到版本中。

基准测试是在上述一台机器上运行测量的。 frame-rust 行来自同一盒子上 frame-rust 自己的 `frame-tools` 二进制文件；正如基准说明所述，Wallpaper Engine 行引用自 frame-rust 的自述文件。

</details>

## 状态

0.5.2 是当前版本。在 Windows 11 x64 上构建并测试；在 Windows 10 上，工作室退回到实心窗口，并且尚未在 Windows 10 硬件上运行。欢迎错误报告和拉取请求。

<a id="build"></a>
## 构建

```
cargo build --release
```

产出 `rustywallpaper.exe`（工作室，根包）和 `rustywallpaper-engine.exe`（`litewall-runtime`）。`python tools/make_installer.py --version 0.5.2` 用这两个文件生成安装程序（需要 Inno Setup 6）；`python tools/package_addon.py` 生成压缩包。`--selector`、`--resident`、`--export-setup` 和 `--import-setup` 是工作室的参数；`rustywallpaper-engine.exe --status` 打印版本和状态，`--help` 列出引擎的命令。

## 社区

问题、想法或值得炫耀的壁纸：[加入 Discord](https://discord.gg/wj9ycNgHV6)。

想自己改变一些事情吗？ [CONTRIBUTING.md](CONTRIBUTING.md) 包含构建、测试和拉取请求规则。使用人工智能编码代理？首先将其指向 [AGENTS.md](AGENTS.md)。

## 致谢

[RustyFiles](https://github.com/gelenmedya/rustyfiles) 设置外观：调色板、HyperGlass 水洗和 `look.json` 规则。来自 Zed 编辑器的 [GPUI](https://gpui.rs) 绘制工作室，[gpui-kit](https://github.com/longbridge/gpui-kit) 提供其控件。来自 [frame-rust](https://github.com/aliumutidiz/frame-rust) 的供应箱添加了场景、SceneScript、场景音频、`.pkg` 读取、wgpu 渲染器和网页壁纸；他们的许可证位于 `THIRD_PARTY_NOTICES.md` 中。使用 [windows-rs](https://github.com/microsoft/windows-rs) 和锁定文件中列出的其他板条箱构建。

## 许可证

MIT，见 `LICENSE`。移植的 crate 及其许可证列在 `THIRD_PARTY_NOTICES.md`。
