<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <b>Deutsch</b> ·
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
  <b>Live-Hintergrundbilder für Windows 10 und 11, von Grund auf in Rust erstellt.</b><br>
  Videos, Standbilder, GIFs, Webseiten und Wallpaper Engine-Szenen hinter Ihren Desktop-Symbolen.<br>
  Ein Studio für jedes Display, 31 Desktop-Widgets und ein Live-Blick auf die Arbeit der Engine.
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>272 MB</h3>privater Speicher für 4K-Video auf drei Displays<br><sub>frame-rust 2.3.3: 1.877 MB</sub></td>
    <td align="center" width="25%"><h3>31</h3>Desktop-Widgets<br><sub>Uhren, Weltzeit, Equalizer, Systemstatistiken</sub></td>
    <td align="center" width="25%"><h3>12</h3>Studiosprachen<br><sub>Türkisch, Deutsch, Hindi, Malayalam, Gujarati und mehr</sub></td>
    <td align="center" width="25%"><h3>5</h3>Hintergrundbilder<br><sub>Video, Bild, GIF, Webseite, Szene</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="MIT-Lizenz"></a>
  <a href="https://discord.gg/tz42eZyNtD"><img src="https://img.shields.io/badge/Discord-join-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Join the Discord"></a>
</p>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-setup-x64.exe"><img src="https://img.shields.io/badge/Download_for_Windows-FF6A1F?style=for-the-badge&logo=windows11&logoColor=white" alt="Download the installer"></a>
  <a href="https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-x64.zip"><img src="https://img.shields.io/badge/Portable_zip-232326?style=for-the-badge" alt="Download the portable zip"></a>
</p>

<p align="center">
  <img src="docs/screenshots/studio-installed.png" alt="RustyWallpaper studio: the installed wallpaper library, the active video wallpaper and its inspector" width="100%">
</p>

<p align="center">
  <a href="#install"><b>Installation</b></a> ·
  <a href="#what-it-does"><b>Was es bewirkt</b></a> ·
  <a href="#screenshots"><b>Screenshots</b></a> ·
  <a href="#benchmarks"><b>Benchmarks</b></a> ·
  <a href="#under-the-hood"><b>Unter der Haube</b></a> ·
  <a href="#build"><b>Bauen</b></a>
</p>

<a id="install"></a>
## Installation

> **Benötigt:** Windows 10 (Version 2004 oder neuer) oder Windows 11, x64 und eine Direct3D 11-GPU. Web-Hintergrundbilder verwenden WebView2.

Download von der [Version v0.5.3](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.3):

| [Installer](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-setup-x64.exe) | [ZIP](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-x64.zip) |
|---|---|
| `rustywallpaper-0.5.3-setup-x64.exe` | `rustywallpaper-0.5.3-x64.zip` |
| Installation pro Benutzer auf `%LOCALAPPDATA%\Programs\RustyWallpaper`, Startmenü-Verknüpfung, optionales Desktop-Symbol und ein Deinstallationseintrag. Keine Administratorrechte. | Entpacken Sie es in einen beliebigen Ordner und führen Sie `rustywallpaper.exe` aus. Halten Sie `rustywallpaper.exe` und `rustywallpaper-engine.exe` zusammen; das Studio startet die Engine selbst. |

> Ihre Bibliothek und Einstellungen in `%LOCALAPPDATA%\RustyWallpaper` überleben eine Deinstallation. Die Binärdateien sind nicht codesigniert, daher fragt SmartScreen möglicherweise einmal nach.

## Höhepunkte

| Hintergrundbilder und Szenen | Displays und Wiedergabelisten | Wiedergabesteuerung |
|---|---|---|
| Videos, Standbilder, GIFs, Webseiten und Wallpaper Engine-Szenen in einer Bibliothek. Funktioniert hinter dem Explorer und im Shell-Modus von rustyfiles. | Hintergrundbilder und Wiedergabelisten pro Display, Clone-and-Span-Layouts, eine Monitorkarte und eine Hintergrundauswahl auf <kbd>Win</kbd>+<kbd>T</kbd> von überall aus. | 31 Desktop-Widgets, 4 Anpassungsmodi, Übergänge, Geschwindigkeit, Audio, Bildbegrenzung, Pausenregeln, Tag/Nacht-Hintergrundbild und Akzentfarbe. |

- **Ein Studio, das den Status anzeigt.** In der Titelleiste wird angezeigt, welches Hintergrundbild aktiv ist und warum es pausiert ist. Bewegen Sie den Mauszeiger darüber, um die einzelnen Anzeigen anzuzeigen.
- **Tastatur.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> oder <kbd>F1</kbd> öffnet die Befehlspalette; <kbd>Win</kbd>+<kbd>T</kbd> öffnet die Vollbild-Hintergrundauswahl.
- **Eine Leistungsseite mit echten Zahlen.** Live-Engine-CPU (% eines Kerns), Speicher, aktuelle Rate, Decoder-Anzahl und Betriebszeit, mit einer einminütigen Ablaufverfolgung und der Voreinstellung, die dieser PC verarbeiten kann.
- **Leichtere Kopien für umfangreiches Video.** Erstellen Sie eine kleinere ffmpeg-Kopie, spielen Sie sie anstelle des Originals ab und lassen Sie das Original unberührt.
- **Szenen, die wirklich bearbeitet werden können.** Wallpaper Engine `.pkg`-Szenen werden mit ihren Ebenen, Effekten, Partikeln und Skripten ausgeführt; Benutzereigenschaften der Szene werden im Inspektor bearbeitet.
- **Speicher auf 4K-Video.** Ein 4K-Video auf drei Displays verbraucht hier 272–273 MB privaten Speicher gegenüber 1.877 MB für die libmpv-Pipeline von frame-rust; siehe [Benchmarks](#benchmarks).
- **Mehr Steuerelemente.** Regeln für automatische Pause, Regeln für Akku und Remote-Sitzung, Tag-/Nachtpläne, Zufallswiedergabe und Schleife der Wiedergabeliste, Exportieren und Importieren einer Setup-Datei.

<a id="screenshots"></a>
## Screenshots

| Widgets | Displays |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets page: active desktop widgets and live previews" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Displays page: monitor map and per-display wallpaper cards" width="100%"> |
| **31 Widgets:** Uhren, Weltzeit, Equalizer-Karten, Layout-Editor und Live-Vorschauen. | **Jeder Monitor für sich:** Ordnen Sie das Layout zu, weisen Sie jedem Display ein Hintergrundbild zu und ziehen Sie dann Hintergrundbilder auf die Karte. |
| **Einstellungen** | **Leistung** |
| <img src="docs/screenshots/studio-preferences.png" alt="Preferences page: appearance, playback and lighter copies" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Performance page: live engine trend and playback presets" width="100%"> |
| Akzentfarbe, Schriftart, Textgröße, Animationen, Übergänge, Wiedergabe und hellere Kopien. | Live-CPU- und Speicherspur, Qualitätsvoreinstellungen, Bildrate, Rendergröße und Qualitätsregler. |

<a id="what-it-does"></a>
## Was es bewirkt

- **Hintergrundbilder auswählen.** Videos, Standbilder, GIFs, Webseiten und Wallpaper Engine `.pkg` Szenen. Fügen Sie sie mit **+ Hinzufügen** hinzu oder legen Sie Dateien oder Ordner im Fenster ab; sie bleiben in `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Anwenden und anordnen.** Bringen Sie das ausgewählte Hintergrundbild mit **Anwenden** auf den Bildschirm. Jedes Display kann über ein eigenes Hintergrundbild oder eine eigene Wiedergabeliste verfügen, auch mit den Modi **Klonen** und **Span**.
- **Wiedergabe abstimmen.** Anpassen, Füllen, Strecken und Zentrieren; Wiedergabegeschwindigkeit; Crossfade- oder Circle-Reveal-Übergänge; fünf visuelle Anpassungen; Audio; Bildratenbegrenzung; Pausenregeln; Tag/Nacht-Hintergrundbild; Akzentfarbe.
- **Widgets verwenden.** 31 Desktop-Widgets, darunter Uhren, Weltzeit und ein Equalizer. Wählen Sie das freigegebene Layout oder das eigene Hintergrundbild und bearbeiten Sie dann die Vorschau und Position eines Widgets.
- **Steuerung über die Tastatur.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> oder <kbd>F1</kbd> öffnet die Befehlspalette: Geben Sie den Namen eines Hintergrundbilds ein und drücken Sie <kbd>Enter</kbd>, um es anzuwenden, oder wählen Sie einen Studio-Befehl wie **Gehe zu Einstellungen** oder **Ton stummschalten/Stummschaltung aufheben**. <kbd>Win</kbd>+<kbd>T</kbd> öffnet die Hintergrundbildauswahl an einer beliebigen Stelle.
- **Leistung.** Die Seite wird mit einer Live-Kostenkarte geöffnet: Engine-CPU (% eines Kerns) in der letzten Minute, aktuelle Rate, Speicher, Decoder und Betriebszeit, mit der von diesem PC unterstützten Qualitätsvoreinstellung.
- **Leichtere Kopien.** Erstellen Sie eine leichtere ffmpeg-Kopie für übergroße Videos und spielen Sie diese stattdessen ab.
- **Fehler rückgängig machen.** Das Löschen oder Löschen einer Wiedergabeliste, das Entfernen eines Wiedergabelistenelements und das Zurücksetzen auf Standardeinstellungen hinterlassen einen sechs Sekunden langen Rückgängig-Toast.
- **Halten Sie ein Setup portabel.** Weisen Sie Hintergrundbilder zu, speichern Sie eine Wiedergabeliste, exportieren Sie eine Setup-Datei und importieren Sie sie auf einem anderen PC. Die Update-Prüfung meldet nur eine neuere Version; Nichts lädt herunter oder installiert sich.

<details>
<summary><b>Alle Funktionen im Detail</b></summary>

**Hintergrundbilder.** Videodateien, Standbilder und GIFs; Webseiten (`.html` oder ein Ordner mit einem `project.json` vom Typ `web`); Wallpaper Engine-Szenen (ein `.pkg`-Archiv oder ein Szenenordner). Jeder Eintrag in der Bibliothek trägt ein Typenschild und zeigt beim Hovern seine Größe an.

**Anzeigen und Wiedergabelisten.** Jede Anzeige erhält ein eigenes Hintergrundbild oder eine eigene Wiedergabeliste. **Clone** füllt jede Anzeige mit einem Hintergrundbild und **Span** erstreckt sich darüber. Die Seite „Anzeigen" ordnet jeden Monitor zu und listet die Hintergrundbildkarten auf. Ziehen Sie eine Karte auf einen Monitor, um ihr das Hintergrundbild zu geben. Playlists werden der Reihe nach oder in zufälliger Reihenfolge abgespielt.

**Wiedergabe.** Anpassungsmodi: Füllen, Anpassen, Strecken und Zentrieren; Geschwindigkeit; Crossfade- oder Circle-Reveal-Übergänge und deren Länge; fünf visuelle Anpassungen (Helligkeit, Kontrast, Sättigung, Farbton, Schärfe); Lautstärke und Stummschaltung; Bildratenbegrenzung; Pausenregeln für eine Vollbild-App, eine fokussierte App, ein abgedecktes Display, Akkuleistung, eine Remote-Sitzung und einen Tag-/Nachtplan.

**Widgets.** 31 Desktop-Widgets, darunter Uhren, Weltzeit, ein Equalizer und Systemstatistiken. Wählen Sie das freigegebene Layout oder das eigene Hintergrundbild, bearbeiten Sie die Eigenschaften des ausgewählten Widgets mit einer Live-Vorschau neben dem Editor, ziehen Sie die Position und fixieren Sie sie.

**Leistung.** Eine Live-Kostenkarte zeigt die Engine-CPU als Anteil eines Kerns, der in der letzten Minute alle 2 Sekunden abgetastet wurde, den privaten Speicher im Vergleich zur Gesamtleistung dieses PCs, die aktuelle Rate, die Anzahl der Decoder, die Betriebszeit und die Qualitätsvoreinstellung, die die Stufe dieses PCs unterstützt.

**Befehlspalette.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> oder <kbd>F1</kbd> öffnet sie. Geben Sie ein, um Hintergrundbilder und Befehle zu filtern: Jede Seite, Anwenden, Anhalten, Stummschalten, Desktop wiederherstellen, Bibliothek aktualisieren, Bibliotheksordner, Hintergrundbild hinzufügen, Anpassungsmodi, Animationseinstellung und Einstellungen zurücksetzen. Pfeiltasten bewegen sich, <kbd>Enter</kbd> führt die Reihe aus, <kbd>Esc</kbd> schließt.

**Leichtere Kopien.** Erstellen Sie eine kleinere ffmpeg-Kopie eines übergroßen Videos mit einer Voreinstellung oder benutzerdefinierten Einstellungen, spielen Sie sie anstelle des Originals ab und lassen Sie das Original unverändert. Die Codierung wird auf der Hälfte der Kerne mit einer unterdurchschnittlichen Priorität ausgeführt und fragt zuerst, wenn sie dazu aufgefordert wird.

**Szenen und Web.** Die ausgewählte Szene oder das ausgewählte Webprojekt listet ihre `project.json`-Eigenschaften im Inspektor auf (Schalter, Auswahlmöglichkeiten, Text, Farben, Schieberegler). Änderungen werden in `web-props.json` gespeichert und an die Engine gesendet. Web- und Szenenhintergründe werden angehalten, während Fenster sie verdecken.

**Setup-Dateien.** Schreibeinstellungen, Widget-Profile, Wiedergabelisten, Favoriten und die Bibliotheksliste werden in eine JSON-Datei exportiert. Der Import lädt sie zurück und meldet fehlende Medien.

**Diagnose.** `studio.log`, `crash.log` und `glass.log` sitzen in `%LOCALAPPDATA%\RustyWallpaper`; In den Einstellungen ist **Protokollordner öffnen** vorhanden, und das Repository enthält Formulare zu Fehlern und Funktionsproblemen.

</details>

### Neu in 0.5.3

- Preferences verfügt über eine Kategorienleiste im RustyFiles-Stil: Aussehen, Playback, Desktop, Automation, Erweiterte Einstellungen und About, jeweils mit Seiten und Karten. Das Suchfeld in der Leiste findet eine Einstellung anhand ihres Namens oder ihrer Beschreibung und springt zur Karte.
- Performance zeigt nur die Zahlen, die Diagramme und die Live-Kosten. Die Wiedergaberegler wurden auf Preferences > Playback > Bildrate, Größe und Speicher verschoben und die Pausenregeln auf Preferences > Pause.
- Die Displays-Seite scrollt erneut zu den unteren Steuerelementen.
- Wenn Sie ein Hintergrundbild auf ein Display ziehen, wird das Display unter dem Zeiger hervorgehoben, und beim ersten Ablegen wird ein noch nie zuvor angezeigtes Hintergrundbild angewendet.

### Neu in 0.5.2

- Das gesamte Studio spricht 12 Sprachen: Türkisch, Deutsch, Spanisch, Französisch, brasilianisches Portugiesisch, Russisch, vereinfachtes und traditionelles Chinesisch, Japanisch, Hindi, Malayalam und Gujarati. Es folgt `look.json`s `language`, dann `--lang`, dann Windows; unbekannte Sprachen greifen auf Englisch zurück.
- Das Studio folgt rustyfiles' `look.json`: Thema und Farben, Akzent, Schriftart und Textgröße, Sprache, Fenstermaterial und HyperGlass. Ohne Datei liest es immer noch ein älteres RustyFiles `settings.toml`. Windows 10 2004 und neuer werden unterstützt, mit einem durchgehenden Fenster, in dem Mica nicht verfügbar ist.
- Web- und Szenenhintergründe werden angehalten, während Fenster sie verdecken, und bei einer vollständig abgedeckten Ausgabe werden keine Frames angezeigt. Sichtbare Monitore in einem Renderer teilen sich eine Dekodierung und einen einzelnen Fortschritt.
- Die ausgewählte Glaslasche erhält eine klarere Linse und sitzt flach, wenn das Fenster maximiert ist.
- Leichtere Kopien kodieren auf der Hälfte der Kerne mit einer unterdurchschnittlichen Priorität, und wenn Sie dazu aufgefordert werden, erscheint eine Bestätigung, bevor eine Kopie erstellt wird.
- Live-Kosten melden die eigene CPU und den privaten Speicher der Engine als Anteil dieses PCs, mit Gesamt-RAM und Kernanzahl.
- Diagnose: `studio.log`, `crash.log` und `glass.log`, eine Schaltfläche zum Öffnen des Protokollordners sowie GitHub-Fehler- und Funktionsformulare.
- Die klassische Shell-Erkennung von Windows 10 wurde behoben, sodass ein Progman, der sein DefView verloren hat, immer noch als Shell zählt.
- Die README-Datei hat eine neue Titelseite mit Logo, Screenshots und Highlights, übersetzt in alle 12 Sprachen.

### Neu in 0.5.1

- Das Pillenfeld in der Titelleiste gibt an, warum das Hintergrundbild pausiert ist („Pausiert · Vollbild auf dieser Anzeige", „Pausiert · Angehalten durch App-Regel") und listet jede Anzeige auf, wenn Sie mit der Maus darüber fahren.
- Bibliothekskacheln tragen beim Bewegen des Mauszeigers ein Markenzeichen (Video, Szene, Web, GIF, Bild) mit der Dateigröße.
- **Ctrl+K** öffnet die Befehlspalette neben **Ctrl+Shift+P**; Wenn Sie den Namen eines Hintergrundbilds eingeben, wird es aufgelistet und mit der Eingabetaste wird es angewendet. Fügt „Gehe zu Displays" und „Töne stummschalten/Stummschaltung aufheben" hinzu.
- Das Löschen oder Löschen einer Wiedergabeliste, das Entfernen eines Wiedergabelistenelements und das Zurücksetzen auf Standardeinstellungen lassen einen Toast mit einem Rückgängigmachen für sechs Sekunden zurück.
- Auf der Seite „Anzeigen" ist die Karte „Hintergründe" über der Karte verschiebbar: Legen Sie ein Hintergrundbild auf einen Monitor, um ihm die entsprechende Anzeige zu geben.
- Die Leistung wird mit einer Live-Preiskarte geöffnet: Die eigene CPU der Engine wird alle 2 Sekunden als Balkenkurve über die letzte Minute abgetastet, und die Qualitätsvoreinstellung, die die Stufe dieses PCs unterstützt, wird mit einem Klick angezeigt.
- Eine leere Bibliothek lädt zum Ablegen ein, anstatt leer zu werden.

<a id="benchmarks"></a>
## Benchmarks

Gemessen am 25.12.2026 auf dieser Maschine: **i7-7700K, GTX 1080, 16 GB RAM, drei Displays mit einer Auflösung von 5040×1920**. Jeder Lauf beruhigte sich vor einer 10-s-Probe. CPU ist der Anteil eines Kerns; Der Speicher besteht aus privaten Bytes.

| Last, drei Ausgänge | RustyWallpaper-CPU | RustyWallpaper privater MB | frame-rust 2.3.3 CPU | frame-rust privater MB |
|---|--:|--:|--:|--:|
| 4K-Video | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| Animierte 2-Ebenen-`.pkg`-Szene | 2.7 / 2.7% | 157 | 1.4 / 1.6% | 149 |
| Statische 2-Ebenen-`.pkg`-Szene | 0.4 / 0.6% | 147 | 0.0 / 0.3% | 145 |

- Je zwei Läufe. Die Video-Zeile von frame-rust läuft mit ihrer mitgelieferten `libmpv-2.dll` (libmpv 2.7), Backend `gpu-next-zero-copy`, Hardware-Dekodierung auf allen drei Ausgängen: 16.9 % und 1877 MB privat, hier 12.0-12.4 % und 272-273 MB.
- Beide parken nach dem ersten Frame eine Standbildszene: ein Mal, GPU im Leerlauf, Arbeitssatz getrimmt, dann nichts, bis sich etwas ändert. frame-tools wartet auf Ereignisse; Dieser Motor wacht zweimal pro Sekunde auf, um nachzuschauen.

<details>
<summary><b>Jede Messung und wie sie durchgeführt wurde</b></summary>

Gleiche Szenen, Arbeitssatz gegen privaten Speicher (30 fps, 3 Ausgänge):

| Programm | Arbeitssatz MB | Privat MB |
|---|---|---|
| RustyWallpaper-Engine, animierte `.pkg` | 19 / 20 | 157 |
| RustyWallpaper-Engine, statische `.pkg` | 4.6 | 147 |
| frame-rust 2.3.3 `frame-tools run-scene`, animierte `.pkg` | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, statische `.pkg` | 2 / 4 | 145 |

Echte Wallpaper Engine-Szene: „Stray Feline" (Workshop 3085606089: 13 Ebenen, 2 Effekte, 2 Partikelsysteme, 1 Marionette, 8 Skripte), 30 fps, 70 s festgelegt, dann 5 Samples von 8 s, Median (Bereich):

| Programm | Bildschirme (Auflösung) | CPU (% eines Kerns) | Arbeitssatz MB | Privat MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| RustyWallpaper-Engine | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| RustyWallpaper-Engine | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- Beide decken standardmäßig jeden Bildschirm ab. Die Zeilen mit einem Bildschirm nutzen die jeweilige eigene Einstellung: frame-rust `--monitor`, diese Engine `behavior.only_output` = `"primary"` (die Einzelausgabe-Option des Studios, die auch eine stabile Kennung eines Bildschirms annimmt). Passen Namen nicht, fallen beide auf alle Ausgänge zurück. frame-tools lief mit `--fps 30 --no-pause --mute`, diese Engine mit den voreingestellten 30 fps.
– Die festgelegte Wartezeit ist für den Arbeitssatz von Bedeutung: Diese Engine schneidet sie nach dem Start und dann alle 60 s ab, sodass eine Stichprobe, die 12 s nach dem Start aufgenommen wurde, ihren vorgetrimmten Arbeitssatz (191–195 MB auf drei Displays) und nicht die konstanten 37–40 MB anzeigt.
- Die CPU-Bereiche sind groß und überlappen sich. Die Lücken zwischen den beiden Motoren liegen innerhalb der Run-to-Run-Spanne dieser Szene. Der private Speicher ist geschlossen: Nach dem ersten Frame einer neuen Szene sammelt diese Engine ihren Skriptmüll und schneidet den Arbeitssatz zu (wie frame-tools es beim Laden tut). Dadurch verschob sich die Zahl mit drei Displays von 299–301 MB auf 290–294 MB gegenüber 289–294 MB bei frame-tools. Die Einzelanzeige-Figur bewegte sich nicht (259 vorher und nachher), also betrachten Sie den Drei-Anzeigen-Gewinn als gering. Eine Anzeige: 260 MB gegenüber frame-tools' 254.
- Wallpaper Engine selbst (`wallpaper64.exe`) ist hier nicht installiert, seine Zeile lässt sich also nicht messen. Das README von frame-rust nennt dieselbe Szene auf einem Ryzen 9 8945H / Radeon 780M mit 1080p30 (ein anderer Rechner): 44.9 MB Arbeitssatz / 226.0 MB privat für frame-rust und 202.3 / 308.6 MB für Wallpaper Engine.

</details>

## Benutzung

- **Hintergründe hinzufügen** mit **+ Hinzufügen** oder durch Ablegen von Dateien oder Ordnern im Fenster.
- **Übernehmen** bringt das ausgewählte Hintergrundbild auf den Bildschirm. Jedes Display kann ein eigenes Hintergrundbild oder eine Playlist haben; Die Klon- und Span-Modi funktionieren ebenfalls.
- <kbd>Win</kbd>+<kbd>T</kbd> öffnet die Vollbild-Hintergrundauswahl von überall aus. Das Tray-Icon bringt das Studio zurück.
- **Einstellungen:** Crossfade- oder Circle-Reveal-Übergang, Geschwindigkeit, Passform, fünf visuelle Anpassungen, Audio, FPS-Begrenzungs- und Pausenregeln, Tag/Nacht-Hintergrundbild, Akzentfarbe, Start- und Update-Prüfung.
- **Extras:** 31 Desktop-Widgets, im Inspektor bearbeitete Szenenbenutzereigenschaften, eine ffmpeg „leichte" Kopie für übergroße Videos, Qualitätsvoreinstellungen und Live-Zähler auf der Leistungsseite.
- Die Update-Prüfung meldet nur eine neuere Version; Nichts lädt herunter oder installiert sich.

## Grenzen

- Kein Workshop- oder Community-Browser; Das Teilen eines Setups bedeutet, dass die Mediendateien mit einer exportierten Setup-Datei gesendet werden.
- Wallpaper Engine-Projekte vom App-Typ werden nicht ausgeführt; Web- und Szenenprojekte schon.
- Gebaut und getestet auf Windows 11 x64. Auf Windows 10 greift das Studio auf den Solid-Look zurück und wurde noch nicht auf echter Windows 10-Hardware ausgeführt.

<a id="under-the-hood"></a>
## Unter der Haube

<details>
<summary><b>Tastatur</b></summary>

| Schlüssel | Aktion |
|---|---|
| <kbd>Win</kbd>+<kbd>T</kbd> | Hintergrundbildauswahl von überall aus; <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> funktioniert auch, wenn eine andere App Win+T besitzt |
| <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> oder <kbd>F1</kbd> | Befehlspalette (Hintergrundbilder und Studiobefehle) |
| <kbd>/</kbd> | Fokussieren Sie die Bibliothekssuche (außerhalb eines Textfelds) |
| <kbd>Space</kbd> | Anhalten oder Fortsetzen der Wiedergabe des Hintergrundbilds (außerhalb eines Textfelds) |
| <kbd>Esc</kbd> | Schließen Sie die Palette, ein Menü oder einen Dialog und leeren Sie das Suchfeld |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>Enter</kbd> | Verschieben und wählen Sie in der Befehlspalette |

</details>

<details>
<summary><b>Projektlayout</b></summary>

| Weg | Was es enthält |
|---|---|
| `src/` | Das Studio: das GPUI-Fenster (`studio.rs`), Seiten und Steuerelemente (`ui/`), die 12 UI-Übersetzungen (`i18n.rs`, `i18n/`), der `look.json`-Reader und der Engine-Client |
| `vendor/litewall/` | Die Engine: `runtime/`-Controller, `core/`-Gemeinschaftsregeln (Anpassung, Pause, Wiedergabelisten, Widgets), `win/`-Desktop-Host und Sonden, `media/` Media Foundation-Decoder und D3D11-Präsentator |
| `vendor/frame-rust/` | Verkaufte Kisten für Szenen und Web-Hintergrundbilder: `scene`, `render`, `script`, `audio`, `pkg`, `web` |
| `tools/`, `installer/` | `package_addon.py` erstellt die Release-Zip; `make_installer.py` und `rustywallpaper.iss` erstellen die Setup-Exe |
| `release/identity.json` | In die Engine kompilierte Repository- und Update-Check-URLs |

</details>

<details>
<summary><b>Umgebungsvariablen</b></summary>

| Variable | Wirkung |
|---|---|
| `RUSTYFILES_LOOK` | Pfad des zu befolgenden `look.json`; rustyfiles legt es fest, wenn das Add-on gestartet wird |
| `RUSTYWALLPAPER_ENGINE` | Pfad der Engine-Exe, die das Studio startet (Standard: neben der Studio-Exe) |
| `RW_PAGE` | Seite, auf der das Studio geöffnet wird: `0` Installed, `1` Playlists, `2` Preferences, `3` Performance |
| `RW_DEBUG` | Debug-Protokollierung: Timings pro Frame von der Engine und zusätzliche Zeilen in `studio.log` |
| `RUST_LOG` | Log-Filter für das Studio (`off`, `error`, `warn`, `info`, `debug`, `trace`) |
| `RUSTYFILES_GLASS_STATS` | HyperGlass-Statistikzeilen (aktiviert auch die Debug-Protokollierung) |
| `RW_STUDIO_ALLOW_MULTI` | Erlauben Sie einen zweiten Studioprozess |

</details>

<details>
<summary><b>Wie es hergestellt wird</b></summary>

Das Studio ist ein Rust-Programm, das mit GPUI über das GPUi-Kit erstellt wurde. Die Engine ist ein separates Rust-Programm, das das Studio startet und über eine lokale Pipe betreibt. GitHub Actions erstellt beide Binärdateien und führt die Kerntests und die Webhost-Tests bei jedem Push aus; Ein Tag erstellt die Zip-Datei und das Installationsprogramm und hängt sie an die Version an.

Bei den Benchmarks handelt es sich um Läufe, die auf der oben genannten Maschine gemessen wurden. Die frame-rust-Zeilen stammen aus frame-rusts eigener `frame-tools`-Binärdatei auf derselben Box; Die Wallpaper Engine-Zeile wird aus der README-Datei von frame-rust zitiert, wie es im Benchmark-Hinweis heißt.

</details>

## Status

0.5.3 ist die aktuelle Version. Gebaut und getestet auf Windows 11 x64; Auf Windows 10 fällt das Studio auf ein solides Fenster zurück und wurde noch nicht auf Windows 10-Hardware ausgeführt. Fehlerberichte und Pull-Requests sind willkommen.

<a id="build"></a>
## Bauen

```
cargo build --release
```

Erzeugt `rustywallpaper.exe` (Studio, das Wurzelpaket) und `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.3` baut aus den beiden das Setup-exe (braucht Inno Setup 6); `python tools/package_addon.py` baut die ZIP. `--selector`, `--resident`, `--export-setup` und `--import-setup` sind die Schalter des Studios; `rustywallpaper-engine.exe --status` druckt Build und Zustand, `--help` listet die Befehle der Engine.

## Community

Fragen, Ideen oder ein Hintergrundbild, das man zeigen sollte: [komm in den Discord](https://discord.gg/tz42eZyNtD).

Du möchtest selbst etwas verändern? [CONTRIBUTING.md](CONTRIBUTING.md) enthält den Build, die Tests und die Pull-Request-Regeln. Verwenden Sie einen KI-Codierungsagenten? Richten Sie es zuerst auf [AGENTS.md](AGENTS.md).

## Danke

[RustyFiles](https://github.com/gelenmedya/rustyfiles) legt den Look fest: die Palette, die HyperGlass-Waschungen und die `look.json`-Regel. [GPUI](https://gpui.rs) aus dem Zed-Editor zeichnet das Studio und [gpui-kit](https://github.com/longbridge/gpui-kit) stellt seine Steuerelemente bereit. Die verkauften Kisten von [frame-rust](https://github.com/aliumutidiz/frame-rust) fügen Szenen, SceneScript, Szenen-Audio, `.pkg`-Lesung, den WGPU-Renderer und Web-Hintergründe hinzu; ihre Lizenzen sind in `THIRD_PARTY_NOTICES.md`. Gebaut mit [windows-rs](https://github.com/microsoft/windows-rs) und anderen in der Sperrdatei aufgeführten Crates.

## Lizenz

MIT; siehe `LICENSE`. Portierte Crates und ihre Lizenzen stehen in `THIRD_PARTY_NOTICES.md`.
