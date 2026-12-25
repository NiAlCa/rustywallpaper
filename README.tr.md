<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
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
  <b>Türkçe</b>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets-logo/rustywallpaper-lockup-for-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets-logo/rustywallpaper-lockup-for-light.svg">
    <img src="assets-logo/rustywallpaper-lockup-for-light.svg" alt="RustyWallpaper" width="560">
  </picture>
</p>

<p align="center">
  <b>Rust'de sıfırdan oluşturulmuş Windows 10 ve 11 için canlı duvar kağıtları.</b><br>
  Masaüstü simgelerinizin arkasında video, hareketsiz görüntüler, GIF'ler, web sayfaları ve Wallpaper Engine sahneleri.<br>
  Her ekran için bir stüdyo, 31 masaüstü widget'ı ve motorun ne yaptığına canlı bir bakış.
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>272 MB</h3>Üç ekranda 4K video için özel bellek<br><sub>frame-rust 2.3.3: 1.877 MB</sub></td>
    <td align="center" width="25%"><h3>31</h3>masaüstü widget'ları<br><sub>saatler, dünya saatleri, ekolayzır, sistem istatistikleri</sub></td>
    <td align="center" width="25%"><h3>12</h3>stüdyo dilleri<br><sub>Türkçe, Almanca, Hintçe, Malayalamca, Guceratça ve daha fazlası</sub></td>
    <td align="center" width="25%"><h3>5</h3>duvar kağıdı çeşitleri<br><sub>video, resim, GIF, web sayfası, sahne</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="MİT Lisansı"></a>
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
  <a href="#install"><b>Kurulum</b></a> ·
  <a href="#what-it-does"><b>Ne işe yarar</b></a> ·
  <a href="#screenshots"><b>Ekran görüntüleri</b></a> ·
  <a href="#benchmarks"><b>Ölçümler</b></a> ·
  <a href="#under-the-hood"><b>Kaputun altında</b></a> ·
  <a href="#build"><b>Derleme</b></a>
</p>

<a id="install"></a>
## Kurulum

> **Gerekenler:** Windows 10 (sürüm 2004 veya daha yenisi) veya Windows 11, x64 ve Direct3D 11 GPU. Web duvar kağıtları WebView2 kullanır.

[V0.5.3 sürümünden](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.3) indirin:

| [Kurulum dosyası](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-setup-x64.exe) | [Zip](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-x64.zip) |
|---|---|
| `rustywallpaper-0.5.3-setup-x64.exe` | `rustywallpaper-0.5.3-x64.zip` |
| `%LOCALAPPDATA%\Programs\RustyWallpaper`'ye kullanıcı başına kurulum, Başlat menüsü kısayolu, isteğe bağlı masaüstü simgesi ve kaldırma girişi. Yönetici hakları yok. | `rustywallpaper.exe`'yi herhangi bir yerde açın ve çalıştırın. `rustywallpaper.exe` ve `rustywallpaper-engine.exe`'yi bir arada tutun; stüdyo motoru kendisi başlatır. |

> `%LOCALAPPDATA%\RustyWallpaper`'deki kitaplığınız ve ayarlarınız kaldırma işlemine rağmen hayatta kalır. İkili dosyalar kod imzalı olmadığından SmartScreen bir kez sorabilir.

## Öne Çıkanlar

| Duvar kağıtları ve sahneler | Ekranlar ve çalma listeleri | Oynatma kontrolleri |
|---|---|---|
| Video, hareketsiz görüntüler, GIF'ler, web sayfaları ve Wallpaper Engine sahneleri tek bir kitaplıkta. Explorer'ın arkasında ve rustyfiles'nin kabuk modunda çalışır. | Her yerden <kbd>Win</kbd>+<kbd>T</kbd>'de ekran başına duvar kağıtları ve çalma listeleri, Klonlama ve Yayma düzenleri, bir monitör haritası ve bir duvar kağıdı seçici. | 31 masaüstü widget'ı, 4 uyum modu, geçişler, hız, ses, çerçeve sınırı, duraklatma kuralları, gündüz/gece duvar kağıdı ve vurgu rengi. |

- **Durumu gösteren bir stüdyo.** Başlık çubuğu hapı, hangi duvar kağıdının canlı olduğunu ve neden duraklatıldığını belirtir. Her bir ekranı görmek için üzerine gelin.
- **Klavye.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> veya <kbd>F1</kbd> komut paletini açar; <kbd>Win</kbd>+<kbd>T</kbd> tam ekran duvar kağıdı seçiciyi açar.
- **Gerçek sayıların yer aldığı bir performans sayfası.** Canlı motor CPU'su (bir çekirdeğin yüzdesi), bellek, mevcut hız, kod çözücü sayısı ve çalışma süresi, bir dakikalık izleme ve bu bilgisayarın işleyebileceği ön ayar.
- **Ağır video için daha hafif kopyalar.** Daha küçük bir ffmpeg kopyası oluşturun, bunu orijinalin yerine oynatın ve orijinale dokunmadan saklayın.
- **Gerçekten düzenlenebilir sahneler.** Wallpaper Engine `.pkg` sahneleri katmanları, efektleri, parçacıkları ve komut dosyalarıyla çalışır; sahne kullanıcı özellikleri Inspector'da düzenlenir.
- **4K videoda bellek.** Üç ekrandaki bir 4K video, frame-rust'nin libmpv ardışık düzeni için 1.877 MB'a karşılık burada 272-273 MB özel bellek kullanır; bkz. [Karşılaştırmalar](#karşılaştırmalar).
- **Daha fazla kontrol.** Otomatik duraklatma kuralları, pil ve uzaktan oturum kuralları, gündüz/gece programları, oynatma listesini karıştırma ve döngüleme, bir kurulum dosyasını dışa ve içe aktarma.

<a id="screenshots"></a>
## Ekran görüntüleri

| Bileşenler | Ekranlar |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets page: active desktop widgets and live previews" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Displays page: monitor map and per-display wallpaper cards" width="100%"> |
| **31 widget:** saatler, dünya saatleri, ekolayzır kartları, düzen düzenleyici ve canlı önizlemeler. | **Her monitör kendi başına:** düzeni eşleyin, ekran başına bir duvar kağıdı atayın ve ardından duvar kağıtlarını haritaya sürükleyin. |
| **Tercihler** | **Performans** |
| <img src="docs/screenshots/studio-preferences.png" alt="Preferences page: appearance, playback and lighter copies" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Performance page: live engine trend and playback presets" width="100%"> |
| Vurgu rengi, yazı tipi, metin boyutu, animasyonlar, geçişler, oynatma ve daha hafif kopyalar. | Canlı CPU ve bellek izi, kalite ön ayarları, kare hızı, işleme boyutu ve kalite düzenleyici. |

<a id="what-it-does"></a>
## Ne işe yarar

- **Duvar kağıtlarını seçin.** Video, hareketsiz görüntüler, GIF'ler, web sayfaları ve Wallpaper Engine `.pkg` sahneleri. **+ Ekle** ile bunları ekleyin veya pencereye dosya veya klasörleri bırakın; `%LOCALAPPDATA%\RustyWallpaper\library`'de kalırlar.
- **Uygula ve düzenle.** Seçilen duvar kağıdını **Uygula** ile ekrana koy. **Klon** ve **Span** modlarıyla her ekranın kendi duvar kağıdı veya çalma listesi olabilir.
- **Oynatmayı ayarlayın.** Sığdır, doldur, uzat ve ortala; oynatma hızı; çapraz geçiş veya daire ortaya çıkarma geçişleri; beş görsel ayarlama; ses; kare hızı sınırı; duraklatma kuralları; gündüz/gece duvar kağıdı; vurgu rengi.
- **Widget'ları kullanın.** Saatler, dünya saatleri ve ekolayzır dahil 31 masaüstü widget'ı. Paylaşılan düzeni veya duvar kağıdının kendi düzenini seçin, ardından widget'ın önizlemesini ve konumunu düzenleyin.
- **Klavyeden kontrol.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> veya <kbd>F1</kbd> komut paletini açar: bir duvar kağıdının adını yazın ve uygulamak için <kbd>Enter</kbd> tuşuna basın veya **Tercihlere Git** veya **Sesleri kapat/aç** gibi bir stüdyo komutu seçin. <kbd>Win</kbd>+<kbd>T</kbd> duvar kağıdı seçiciyi her yerde açar.
- **Performans.** Sayfa, canlı maliyet kartıyla açılır: son dakikadaki motor CPU'su (bir çekirdeğin yüzdesi), mevcut hız, bellek, kod çözücüler ve çalışma süresi, bu bilgisayarın desteklediği kalite ön ayarıyla.
- **Daha hafif kopyalar.** Büyük boyutlu videolar için daha hafif bir ffmpeg kopyası oluşturun ve onun yerine onu oynatın.
- **Hataları geri alın.** Bir çalma listesini silmek veya temizlemek, bir çalma listesi öğesini kaldırmak ve Varsayılanları sıfırlamak, altı saniyelik Geri Alma işlemine neden olur.
- **Kurulumu taşınabilir tutun.** Duvar kağıtları atayın, bir çalma listesi kaydedin, bir kurulum dosyasını dışa aktarın ve başka bir bilgisayara aktarın. Güncelleme kontrolü yalnızca daha yeni bir sürümü bildirir; hiçbir şey kendi kendine indirilmez veya kurulmaz.

<details>
<summary><b>Tüm özellikler ayrıntılı olarak</b></summary>

**Duvar kağıtları.** Video dosyaları, hareketsiz görüntüler ve GIF'ler; web sayfaları (`.html` veya `web` tipi `project.json`'ye sahip bir klasör); Wallpaper Engine sahneleri (bir `.pkg` arşivi veya bir sahne klasörü). Kütüphanedeki her giriş bir tür rozet taşır ve boyutu fareyle üzerine gelindiğinde gösterilir.

**Ekranlar ve çalma listeleri.** Her ekranın kendi duvar kağıdı veya çalma listesi vardır; **Clone** her ekranı bir duvar kağıdıyla doldurur ve **Span** bir tanesini bunların üzerine uzatır. Görüntüler sayfası her monitörü eşleştirir ve duvar kağıdı kartlarını listeler; Duvar kağıdını vermek için bir kartı monitöre sürükleyin. Çalma listeleri sırayla veya karıştırılarak oynatılır.

**Oynatma.** Doldurma, sığdırma, uzatma ve ortalama sığdırma modları; hız; çapraz geçiş veya daire ortaya çıkarma geçişleri ve bunların uzunlukları; beş görsel ayar (parlaklık, kontrast, doygunluk, renk tonu, keskinlik); ses seviyesi ve sessize alma; kare hızı sınırı; tam ekran bir uygulama, odaklanmış bir uygulama, kapalı bir ekran, pil gücü, uzaktan oturum ve gündüz/gece programı için duraklatma kuralları.

**Widget'lar.** Saatler, dünya saatleri, ekolayzır ve sistem istatistiklerini içeren 31 masaüstü widget'ı. Paylaşılan düzeni veya duvar kağıdının kendi düzenini seçin, seçilen widget'in özelliklerini düzenleyicinin yanındaki canlı önizlemeyle düzenleyin, konumunu sürükleyin ve yerlerine kilitleyin.

**Performans.** Canlı maliyet kartı, motor CPU'sunu, son dakika içinde her 2 saniyede bir örneklenen bir çekirdeğin payı olarak, bu bilgisayarın toplam miktarına göre özel belleği, mevcut hızı, kod çözücü sayısını, çalışma süresini ve bu bilgisayarın katmanının desteklediği kalite ön ayarını gösterir.

**Komut paleti.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> veya <kbd>F1</kbd> onu açar. Duvar kağıtlarını ve komutları filtrelemek için yazın: her sayfada, Uygula, duraklat, sessize al, masaüstünü geri yükle, kitaplığı yenile, kitaplık klasörü, duvar kağıdı ekle, sığdırma modları, animasyon ayarı ve tercihleri ​​sıfırla. Ok tuşları hareket eder, <kbd>Enter</kbd> satırı çalıştırır, <kbd>Esc</kbd> kapatır.

**Daha hafif kopyalar.** Büyük boyutlu bir videonun önceden ayarlanmış veya özel ayarlarla daha küçük bir ffmpeg kopyasını oluşturun, orijinalin yerine oynatın ve orijinale dokunmadan saklayın. Kodlama, çekirdeklerin yarısında normalin altında bir öncelikle çalışır ve sorulduğunda ilk önce sorar.

**Sahneler ve web.** Seçilen sahne veya web projesi, Denetçi'de `project.json` özelliklerini (anahtarlar, seçimler, metin, renkler, kaydırıcılar) listeler. Düzenlemeler `web-props.json`'ye kaydedilir ve motora gönderilir. Web ve sahne duvar kağıtları, pencereler bunları kaplarken duraklar.

**Kurulum dosyaları.** Yazma ayarlarını, widget profillerini, çalma listelerini, favorileri ve kitaplık listesini tek bir JSON dosyasına dışa aktarın; İçe aktarma bunları geri yükler ve eksik medyayı bildirir.

**Tanılama.** `studio.log`, `crash.log` ve `glass.log`, `%LOCALAPPDATA%\RustyWallpaper`'de bulunur; Tercihler **Açık günlük klasörü** içerir ve depoda hata ve özellik sorunu formları bulunur.

</details>

### 0.5.3'teki yenilikler

- Preferences, RustyFiles tarzında bir kategori rayına sahiptir: Görünüm, Playback, Desktop, Automation, Gelişmiş ayarlar ve About, her biri sayfa ve kart içerir. Raydaki arama kutusu, adına veya açıklamasına göre bir ayarı bulur ve karta atlar.
- Performance yalnızca sayıları, grafikleri ve canlı maliyeti gösterir. Oynatma kadranları Preferences > Playback > Kare hızı, boyut ve bellek seçeneğine ve ne zaman duraklatılacağı kuralları Preferences > Duraklat seçeneğine taşındı.
- Displays sayfası tekrar alt kontrollere kaydırılır.
- Bir duvar kağıdını ekrana sürüklemek, işaretçinin altındaki ekranı vurgular ve daha önce hiç gösterilmeyen bir duvar kağıdı ilk düşüşte uygulanır.

### 0.5.2'deki yenilikler

- Stüdyonun tamamı 12 dil konuşuyor: Türkçe, Almanca, İspanyolca, Fransızca, Brezilya Portekizcesi, Rusça, Basitleştirilmiş ve Geleneksel Çince, Japonca, Hintçe, Malayalam ve Gujarati. `look.json`'nin `language`'sini, ardından `--lang`'yi ve ardından Windows'yi takip ediyor; bilinmeyen diller İngilizceye geri döner.
- Stüdyo rustyfiles' `look.json`'yi takip ediyor: tema ve renkler, vurgu, yazı tipi ve metin boyutu, dil, pencere malzemesi ve HyperGlass. Dosya olmadan eski bir RustyFiles `settings.toml`'yi okumaya devam eder. Windows 10 2004 ve daha yenisi, Mika'nın mevcut olmadığı katı bir pencereyle desteklenir.
- Web ve sahne duvar kağıtları, pencereler onları kaplarken duraklar ve tamamen kaplanmış bir çıktı, hiçbir kareyi ilerletmez. Bir oluşturucudaki görünür monitörler bir kod çözmeyi ve tek bir ilerlemeyi paylaşır.
- Seçilen cam sekmesi daha net bir mercek alır ve pencere büyütüldüğünde düz durur.
- Daha hafif kopyalar, çekirdeklerin yarısında normalin altında bir öncelikle kodlanır ve istendiğinde bir kopya yapılmadan önce bir onay görüntülenir.
- Canlı maliyet, motorun kendi CPU'sunu ve özel belleğini, toplam RAM ve çekirdek sayısıyla birlikte bu bilgisayarın payı olarak raporlar.
- Tanılama: `studio.log`, `crash.log` ve `glass.log`, Günlük klasörünü aç düğmesi ve GitHub hata ve özellik formları.
- Windows 10 klasik kabuk tespiti düzeltildi, dolayısıyla DefView özelliğini kaybeden bir Progman hala kabuk olarak sayılıyor.
- README'nin 12 dile çevrilmiş, logo, ekran görüntüleri ve önemli noktalar içeren yeni bir ön sayfası var.

### 0.5.1'de yenilikler

- Başlık çubuğu hapı, duvar kağıdının neden duraklatıldığını belirtir ("Duraklatıldı · bu ekranda tam ekran", "Duraklatıldı · uygulama kuralı tarafından duraklatıldı") ve fareyle üzerine gelindiğinde her ekranı listeler.
- Kitaplık döşemeleri, fareyle üzerine gelindiğinde dosya boyutunu gösteren bir tür rozet (Video, Sahne, Web, GIF, Resim) taşır.
- **Ctrl+K**, **Ctrl+Shift+P**'nin yanındaki komut paletini açar; Bir duvar kağıdının adını yazmak onu listeler ve Enter bunu uygular. Ekranlara Git ve Sesleri Kapatma/Sesi Açma özelliklerini ekler.
- Bir çalma listesini silmek veya temizlemek, bir çalma listesi öğesini kaldırmak ve Varsayılanları sıfırlamak, altı saniye boyunca Geri Al ile birlikte bir tost bırakır.
- Ekranlar sayfasında, haritanın üzerindeki Duvar Kağıtları kartı sürüklenebilir: bu ekranı vermek için monitöre bir duvar kağıdı bırakın.
- Performans bir Canlı maliyet kartıyla açılır: Motorun kendi CPU'su, son dakikada bir çubuk izi olarak her 2 saniyede bir örneklenir ve bu bilgisayarın katmanının tek tıklamayla desteklediği kalite ön ayarı.
-Boş bir kütüphane, boş kalmak yerine bir damlaya davetiye çıkarır.

<a id="benchmarks"></a>
## Ölçümler

Bu makinede 2026-12-25'te ölçülmüştür: **i7-7700K, GTX 1080, 16 GB RAM, 5040×1920 boyutunda üç ekran**. Her çalışma 10 saniyelik bir numuneden önce tamamlandı. CPU bir çekirdeğin payıdır; bellek özel baytlardır.

| İş yükü, üç çıktı | RustyWallpaper CPU | RustyWallpaper özel MB | frame-rust 2.3.3 CPU | frame-rust özel MB |
|---|--:|--:|--:|--:|
| 4K video | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| Animasyonlu 2 katmanlı `.pkg` sahnesi | 2.7 / 2.7% | 157 | 1.4 / 1.6% | 149 |
| Statik 2 katmanlı `.pkg` sahnesi | 0.4 / 0.6% | 147 | 0.0 / 0.3% | 145 |

- Her biri iki çalışma. frame-rust'ın video satırı kendi getirdiği `libmpv-2.dll` (libmpv 2.7), `gpu-next-zero-copy` arka ucu ve üç çıkışta da donanımsal çözme ile: %16.9 ve 1877 MB özel bellek; burada %12.0-12.4 ve 272-273 MB.
- Her ikisi de ilk kareden sonra sabit bir sahneyi park eder: bir boya, GPU boşta, çalışma seti kırpılır, ardından bir şeyler değişene kadar hiçbir şey yapılmaz. frame-tools olayları bekler; Bu motor bakmak için saniyede iki kez uyanıyor.

<details>
<summary><b>Her ölçüm ve nasıl alındığı</b></summary>

Aynı sahneler, özel belleğe karşı çalışma seti (30 fps, 3 çıkış):

| Program | Çalışma kümesi MB | Özel MB |
|---|---|---|
| RustyWallpaper motoru, hareketli `.pkg` | 19 / 20 | 157 |
| RustyWallpaper motoru, sabit `.pkg` | 4.6 | 147 |
| frame-rust 2.3.3 `frame-tools run-scene`, hareketli `.pkg` | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, sabit `.pkg` | 2 / 4 | 145 |

Gerçek Wallpaper Engine sahnesi: "Başıboş Kedi" (Atölye 3085606089: 13 katman, 2 efekt, 2 parçacık sistemi, 1 kukla, 8 komut dosyası), 30 fps, 70 sn sabit, ardından 8 sn'lik 5 örnek, medyan (aralık):

| Program | Ekranlar (çözünürlük) | CPU (tek çekirdeğin %) | Çalışma kümesi MB | Özel MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| RustyWallpaper motoru | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| RustyWallpaper motoru | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- İkisi de varsayılan olarak her ekranı kapsar. Tek ekranlı satırlarda her motorun kendi ayarı kullanılır: frame-rust `--monitor`, bu motor `behavior.only_output` = `"primary"` (stüdyonun tek çıkış seçeneği, bir ekranın kararlı kimliğini de kabul eder). Ad eşleşmezse tüm çıkışlara düşer. frame-tools `--fps 30 --no-pause --mute` ile, bu motor varsayılan 30 fps ile çalıştı.
- Yerleşik bekleme, çalışma seti için önemlidir: bu motor, çalıştırmadan sonra ve ardından her 60 saniyede bir keser, böylece başlatmadan 12 saniye sonra alınan bir örnek, sabit 37-40 MB yerine ön-kırpma çalışma setini (üç ekranda 191-195 MB) okur.
- CPU aralıkları geniş ve örtüşüyor; iki motor arasındaki boşluklar bu sahnenin koşudan koşuya yayılımının içindedir. Özel hafıza yakındır: yeni bir sahnenin ilk karesinden sonra bu motor, komut dosyası çöplerini toplar ve çalışma setini kırpar (frame-tools'nin yükte yaptığı gibi). Bu, frame-tools'nin 289-294 MB'ına karşılık üç ekranlı rakamı 299-301 MB'tan 290-294 MB'a çıkardı; tek ekranlı rakam hareket etmedi (öncesi ve sonrası 259), bu nedenle üç ekranlı kazancı küçük olarak değerlendirin. Tek ekran: frame-tools' 254'e karşı 260 MB.
- Wallpaper Engine'in kendisi (`wallpaper64.exe`) burada kurulu değil, o satır ölçülemez. frame-rust'ın README'si aynı sahneyi başka bir makinede Ryzen 9 8945H / Radeon 780M, 1080p30 için frame-rust'ta 44.9 MB çalışma kümesi / 226.0 MB özel, Wallpaper Engine'de 202.3 / 308.6 MB olarak veriyor.

</details>

## Kullanım

- **+ Ekle** ile veya pencereye dosya veya klasörleri bırakarak **duvar kağıtları ekleyin**.
- **Uygula** seçilen duvar kağıdını ekrana yerleştirir. Her ekranın kendi duvar kağıdı veya çalma listesi olabilir; Klonlama ve Yayılma modları da çalışır.
- <kbd>Win</kbd>+<kbd>T</kbd>, tam ekran duvar kağıdı seçiciyi her yerden açar. Tepsi simgesi stüdyoyu geri getirir.
- **Tercihler:** çapraz geçiş veya daire ortaya çıkarma geçişi, hız, uyum, beş görsel ayar, ses, fps sınırı ve duraklatma kuralları, gündüz/gece duvar kağıdı, vurgu rengi, başlatma ve güncelleme kontrolü.
- **Ekstralar:** 31 masaüstü widget'ı, Inspector'da düzenlenen sahne kullanıcı özellikleri, büyük boyutlu videolar için bir ffmpeg "hafif" kopya, kalite ön ayarları ve Performans sayfasındaki canlı sayaçlar.
- Güncelleme kontrolü yalnızca daha yeni bir sürümü bildirir; hiçbir şey kendi kendine indirilmez veya kurulmaz.

## Sınırlar

- Atölye veya topluluk tarayıcısı yok; bir kurulumun paylaşılması, medya dosyalarının dışa aktarılan bir kurulum dosyasıyla birlikte gönderilmesi anlamına gelir.
- Uygulama tipi Wallpaper Engine projeleri çalışmıyor; web ve sahne projeleri bunu yapar.
- Windows 11 x64 üzerinde oluşturulmuş ve test edilmiştir. Windows 10'de stüdyo Sağlam görünüme geri dönüyor ve henüz gerçek Windows 10 donanımı üzerinde çalıştırılmadı.

<a id="under-the-hood"></a>
## Kaputun altında

<details>
<summary><b>Klavye</b></summary>

| Anahtarlar | Aksiyon |
|---|---|
| <kbd>Win</kbd>+<kbd>T</kbd> | Her yerden duvar kağıdı seçici; <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd>, başka bir uygulama Win+T'ye sahip olduğunda da çalışır |
| <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> veya <kbd>F1</kbd> | Komut paleti (duvar kağıtları ve stüdyo komutları) |
| <kbd>/</kbd> | Kütüphane aramasına odaklanın (metin alanının dışında) |
| <kbd>Space</kbd> | Oynatılan duvar kağıdını duraklatın veya devam ettirin (metin alanının dışında) |
| <kbd>Esc</kbd> | Paleti, menüyü veya iletişim kutusunu kapatın ve arama alanını temizleyin |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>Enter</kbd> | Komut paletinde taşıyın ve seçin |

</details>

<details>
<summary><b>Proje düzeni</b></summary>

| Yol | Ne tutar |
|---|---|
| `src/` | Stüdyo: GPUI penceresi (`studio.rs`), sayfalar ve kontroller (`ui/`), 12 kullanıcı arayüzü çevirisi (`i18n.rs`, `i18n/`), `look.json` okuyucu ve motor istemcisi |
| `vendor/litewall/` | Motor: `runtime/` denetleyici, `core/` paylaşılan kurallar (sığdır, duraklat, çalma listeleri, widget'lar), `win/` masaüstü ana bilgisayarı ve probları, `media/` Media Foundation kod çözücüsü ve D3D11 sunucusu |
| `vendor/frame-rust/` | Sahneler ve web duvar kağıtları için satılan kasalar: `scene`, `render`, `script`, `audio`, `pkg`, `web` |
| `tools/`, `installer/` | `package_addon.py` yayın zip'ini oluşturur; `make_installer.py` ve `rustywallpaper.iss` kurulum exe'sini oluşturur |
| `release/identity.json` | Motorda derlenen depo ve güncelleme kontrolü URL'leri |

</details>

<details>
<summary><b>Ortam değişkenleri</b></summary>

| Değişken | Etki |
|---|---|
| `RUSTYFILES_LOOK` | `look.json`'nin izlenecek yolu; rustyfiles, eklentiyi başlattığında bunu ayarlar |
| `RUSTYWALLPAPER_ENGINE` | Stüdyonun başlatıldığı motor exe'sinin yolu (varsayılan: stüdyo exe'sinin yanında) |
| `RW_PAGE` | Stüdyonun açıldığı sayfa: `0` Yüklü, `1` Çalma Listeleri, `2` Tercihleri, `3` Performansı |
| `RW_DEBUG` | Hata ayıklama günlüğü: motordan kare başına zamanlamalar ve `studio.log`'deki ekstra satırlar |
| `RUST_LOG` | Stüdyo için günlük filtresi (`off`, `error`, `warn`, `info`, `debug`, `trace`) |
| `RUSTYFILES_GLASS_STATS` | HyperGlass istatistik satırları (aynı zamanda hata ayıklama oturum açma özelliğini de açar) |
| `RW_STUDIO_ALLOW_MULTI` | İkinci bir stüdyo sürecine izin ver |

</details>

<details>
<summary><b>Nasıl yapılır</b></summary>

Stüdyo, GPUI ile gpui-kit aracılığıyla çizilmiş bir Rust programıdır. Motor, stüdyonun başlattığı ve yerel bir boru üzerinden çalıştırdığı ayrı bir Rust programıdır. GitHub Actions, her iki ikili dosyayı da oluşturur ve her aktarımda temel testleri ve web ana bilgisayar testlerini çalıştırır; bir etiket zip dosyasını ve yükleyiciyi oluşturur ve bunları sürüme ekler.

Karşılaştırmalar yukarıda adı geçen bir makinede ölçülen çalışmalardır. frame-rust satırları, frame-rust'nin aynı kutudaki kendi `frame-tools` ikili dosyasından gelir; Karşılaştırmalar notunda belirtildiği gibi Wallpaper Engine satırı frame-rust'nin README dosyasından alıntılanmıştır.

</details>

## Durum

0.5.3 mevcut sürümdür. Windows 11 x64 üzerinde oluşturulmuş ve test edilmiştir; Windows 10'de stüdyo sağlam bir pencereye geri döner ve henüz Windows 10 donanımında çalıştırılmamıştır. Hata raporları ve çekme istekleri memnuniyetle karşılanır.

<a id="build"></a>
## Derleme

```
cargo build --release
```

`rustywallpaper.exe` (stüdyo, kök paket) ve `rustywallpaper-engine.exe` (`litewall-runtime`) üretilir. `python tools/make_installer.py --version 0.5.3` bu iki dosyadan kurulum exe'sini oluşturur (Inno Setup 6 gerekir); `python tools/package_addon.py` zip dosyasını oluşturur. `--selector`, `--resident`, `--export-setup` ve `--import-setup` stüdyonun bayraklarıdır; `rustywallpaper-engine.exe --status` derlemeyi ve durumu yazdırır, `--help` moturun komutlarını listeler.

## Topluluk

Sorular, fikirler ya da gösterilmeye değer bir duvar kağıdı: [Discord'a gelin](https://discord.gg/tz42eZyNtD).

Kendiniz bir şeyi değiştirmek ister misiniz? [CONTRIBUTING.md](CONTRIBUTING.md) derlemeye, testlere ve çekme isteği kurallarına sahiptir. Yapay zeka kodlama aracısı mı kullanıyorsunuz? Önce [AGENTS.md](AGENTS.md)'ye yönlendirin.

## Teşekkürler

[RustyFiles](https://github.com/gelenmedya/rustyfiles) görünümü ayarlayın: palet, HyperGlass yıkamalar ve `look.json` kuralı. Zed editöründeki [GPUI](https://gpui.rs) stüdyoyu çizer ve [gpui-kit](https://github.com/longbridge/gpui-kit) kontrollerini sağlar. [frame-rust](https://github.com/aliumutidiz/frame-rust) adresinden sağlanan kasalar; sahneler, SceneScript, sahne sesi, `.pkg` okuma, wgpu oluşturucu ve web duvar kağıtları ekler; lisansları `THIRD_PARTY_NOTICES.md`'dedir. [windows-rs](https://github.com/microsoft/windows-rs) ve kilit dosyasında listelenen diğer kasalarla oluşturulmuştur.

## Lisans

MIT; `LICENSE` dosyasına bakın. Aktarılan crate'ler ve lisansları `THIRD_PARTY_NOTICES.md` içinde listelenir.
