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
  <b>Français</b> ·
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
  <b>Fonds d'écran animés pour Windows 10 et 11, créés à partir de zéro dans Rust.</b><br>
  Vidéos, images fixes, GIF, pages Web et scènes Wallpaper Engine derrière les icônes de votre bureau.<br>
  Un studio pour chaque écran, 31 widgets de bureau et un aperçu en direct de ce que fait le moteur.
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>272 MB</h3>mémoire privée pour vidéo 4K sur trois écrans<br><sub>frame-rust 2.3.3 : 1 877 Mo</sub></td>
    <td align="center" width="25%"><h3>31</h3>widgets de bureau<br><sub>horloges, heure mondiale, égaliseur, statistiques système</sub></td>
    <td align="center" width="25%"><h3>12</h3>langues studio<br><sub>Turc, allemand, hindi, malayalam, gujarati et plus</sub></td>
    <td align="center" width="25%"><h3>5</h3>types de fonds d'écran<br><sub>vidéo, image, GIF, page Web, scène</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="Licence MIT"></a>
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
  <a href="#what-it-does"><b>Ce qu'il fait</b></a> ·
  <a href="#screenshots"><b>Captures d'écran</b></a> ·
  <a href="#benchmarks"><b>Benchmarks</b></a> ·
  <a href="#under-the-hood"><b>Sous le capot</b></a> ·
  <a href="#build"><b>Compilation</b></a>
</p>

<a id="install"></a>
## Installation

> **Besoin :** Windows 10 (version 2004 ou ultérieure) ou Windows 11, x64 et un GPU Direct3D 11. Les fonds d'écran Web utilisent WebView2.

Téléchargez depuis la [version v0.5.3](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.3) :

| [Programme d'installation](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-setup-x64.exe) | [Zip](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-x64.zip) |
|---|---|
| `rustywallpaper-0.5.3-setup-x64.exe` | `rustywallpaper-0.5.3-x64.zip` |
| Installation par utilisateur sur `%LOCALAPPDATA%\Programs\RustyWallpaper`, raccourci du menu Démarrer, icône de bureau facultative et entrée de désinstallation. Aucun droit d'administrateur. | Décompressez n'importe où et exécutez `rustywallpaper.exe`. Gardez `rustywallpaper.exe` et `rustywallpaper-engine.exe` ensemble ; le studio démarre le moteur lui-même. |

> Votre bibliothèque et vos paramètres dans `%LOCALAPPDATA%\RustyWallpaper` survivent à une désinstallation. Les binaires ne sont pas signés par code, donc SmartScreen peut le demander une seule fois.

## Points forts

| Fonds d'écran et scènes | Écrans et listes de lecture | Commandes de lecture |
|---|---|---|
| Vidéo, images fixes, GIF, pages Web et scènes Wallpaper Engine, dans une seule bibliothèque. Fonctionne derrière Explorer et en mode shell rustyfiles. | Fonds d'écran et listes de lecture par affichage, dispositions Clone et Span, une carte de moniteur et un sélecteur de fond d'écran sur <kbd>Win</kbd>+<kbd>T</kbd> depuis n'importe où. | 31 widgets de bureau, 4 modes d'ajustement, transitions, vitesse, audio, capuchon de cadre, règles de pause, fond d'écran jour/nuit et couleur d'accentuation. |

- **Un studio qui montre l'état.** La barre de titre indique quel fond d'écran est en direct et pourquoi il est en pause. Passez-le pour voir chaque affichage.
- **Clavier.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> ou <kbd>F1</kbd> ouvre la palette de commandes ; <kbd>Win</kbd>+<kbd>T</kbd> ouvre le sélecteur de fond d'écran plein écran.
- **Une page de performances avec des chiffres réels.** Processeur du moteur en direct (% d'un cœur), mémoire, taux actuel, nombre de décodeurs et temps de disponibilité, avec une trace d'une minute et le préréglage que ce PC peut gérer.
- **Copies plus légères pour les vidéos lourdes.** Créez une copie ffmpeg plus petite, lisez-la à la place de l'original et conservez l'original intact.
- **Scènes réellement modifiables.** Les scènes Wallpaper Engine `.pkg` s'exécutent avec leurs calques, effets, particules et scripts ; les propriétés de l'utilisateur de la scène sont modifiées dans l'inspecteur.
- **Mémoire sur vidéo 4K.** Une vidéo 4K sur trois écrans utilise ici 272 à 273 Mo de mémoire privée contre 1 877 Mo pour le pipeline libmpv de frame-rust ; voir [Benchmarks](#benchmarks).
- **Plus de contrôles.** Règles de pause automatique, règles de batterie et de session à distance, horaires jour/nuit, lecture aléatoire et boucle de playlist, exportation et importation d'un fichier de configuration.

<a id="screenshots"></a>
## Captures d'écran

| Widgets | Écrans |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets page: active desktop widgets and live previews" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Displays page: monitor map and per-display wallpaper cards" width="100%"> |
| **31 widgets :** horloges, heure mondiale, cartes d'égaliseur, éditeur de mise en page et aperçus en direct. | **Chaque écran séparément :** cartographiez la disposition, attribuez un fond d'écran par écran, puis faites glisser les fonds d'écran sur la carte. |
| **Préférences** | **Performances** |
| <img src="docs/screenshots/studio-preferences.png" alt="Preferences page: appearance, playback and lighter copies" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Performance page: live engine trend and playback presets" width="100%"> |
| Couleur d'accentuation, police, taille du texte, animations, transitions, lecture et copies plus légères. | Trace du processeur et de la mémoire en direct, préréglages de qualité, fréquence d'images, taille de rendu et régulateur de qualité. |

<a id="what-it-does"></a>
## Ce qu'il fait

- **Choisissez des fonds d'écran.** Vidéo, images fixes, GIF, pages Web et scènes Wallpaper Engine `.pkg`. Ajoutez-les avec **+ Ajouter** ou déposez des fichiers ou des dossiers sur la fenêtre ; ils restent dans `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Appliquer et organiser.** Mettez le fond d'écran sélectionné à l'écran avec **Appliquer**. Chaque écran peut avoir son propre fond d'écran ou playlist, avec également les modes **Clone** et **Span**.
- **Régler la lecture.** Ajuster, remplir, étirer et centrer ; vitesse de lecture ; transitions en fondu enchaîné ou en révélation de cercle ; cinq ajustements visuels ; audio ; plafond de fréquence d'images ; règles de pause ; papier peint jour/nuit ; couleur d'accent.
- **Utilisez des widgets.** 31 widgets de bureau, dont des horloges, l'heure mondiale et un égaliseur. Choisissez la mise en page partagée ou celle d'un fond d'écran, puis modifiez l'aperçu et la position d'un widget.
- **Contrôle depuis le clavier.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> ou <kbd>F1</kbd> ouvre la palette de commandes : saisissez le nom d'un fond d'écran et appuyez sur <kbd>Enter</kbd> pour l'appliquer, ou choisissez une commande de studio telle que **Aller dans les Préférences** ou **Mettre/activer les sons**. <kbd>Win</kbd>+<kbd>T</kbd> ouvre le sélecteur de papier peint n'importe où.
- **Performances.** La page s'ouvre avec une carte de coût en direct : CPU du moteur (% d'un cœur) sur la dernière minute, taux actuel, mémoire, décodeurs et disponibilité, avec le préréglage de qualité pris en charge par ce PC.
- **Copies plus légères.** Créez une copie ffmpeg plus légère pour les vidéos surdimensionnées et lisez-la à la place.
- **Annuler les erreurs.** La suppression ou l'effacement d'une liste de lecture, la suppression d'un élément de liste de lecture et la réinitialisation des valeurs par défaut laissent un toast d'annulation de six secondes.
- **Gardez une configuration portable.** Attribuez des fonds d'écran, enregistrez une liste de lecture, exportez un fichier de configuration et importez-le sur un autre PC. La vérification des mises à jour signale uniquement une version plus récente ; rien ne se télécharge ou ne s'installe tout seul.

<details>
<summary><b>Chaque fonctionnalité en détail</b></summary>

**Fonds d'écran.** Fichiers vidéo, images fixes et GIF ; des pages Web (`.html` ou un dossier avec un `project.json` de type `web`) ; Scènes Wallpaper Engine (une archive `.pkg` ou un dossier de scènes). Chaque entrée de la bibliothèque porte un gentil badge et affiche sa taille en survol.

**Affichages et listes de lecture.** Chaque écran dispose de son propre fond d'écran ou liste de lecture ; **Clone** remplit chaque écran avec un fond d'écran et **Span** en étend un sur eux. La page Affichages mappe chaque moniteur et répertorie les cartes de fond d'écran ; faites glisser une carte sur un moniteur pour lui donner ce fond d'écran. Les listes de lecture sont lues dans l'ordre ou de manière aléatoire.

**Lecture.** Modes d'ajustement remplissage, ajustement, étirement et centre ; vitesse; transitions en fondu enchaîné ou en cercle et leur longueur ; cinq réglages visuels (luminosité, contraste, saturation, teinte, netteté) ; volume audio et sourdine ; plafond de fréquence d'images ; règles de pause pour une application plein écran, une application ciblée, un écran couvert, l'alimentation de la batterie, une session à distance et un programme jour/nuit.

**Widgets.** 31 widgets de bureau, dont des horloges, l'heure mondiale, un égaliseur et des statistiques système. Choisissez la mise en page partagée ou celle d'un fond d'écran, modifiez les propriétés du widget sélectionné avec un aperçu en direct à côté de l'éditeur, faites glisser sa position et verrouillez-les en place.

**Performances.** Une carte de coût en direct montre le processeur du moteur en tant que part d'un cœur échantillonné toutes les 2 s au cours de la dernière minute, la mémoire privée par rapport au total de ce PC, la fréquence actuelle, le nombre de décodeurs, la disponibilité et le préréglage de qualité pris en charge par le niveau de ce PC.

**Palette de commandes.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> ou <kbd>F1</kbd> l'ouvre. Tapez pour filtrer les fonds d'écran et les commandes : chaque page, appliquer, mettre en pause, mettre en sourdine, restaurer le bureau, actualiser la bibliothèque, le dossier de la bibliothèque, ajouter un fond d'écran, les modes d'ajustement, les paramètres d'animation et réinitialiser les préférences. Les touches fléchées se déplacent, <kbd>Enter</kbd> exécute la ligne, <kbd>Esc</kbd> se ferme.

**Copies plus légères.** Créez une copie ffmpeg plus petite d'une vidéo surdimensionnée avec des paramètres prédéfinis ou personnalisés, lisez-la à la place de l'original et conservez l'original intact. L'encodage s'exécute avec une priorité inférieure à la normale sur la moitié des cœurs et demande en premier lorsque cela est demandé.

**Scènes et web.** La scène ou le projet web sélectionné répertorie ses propriétés `project.json` dans l'inspecteur (commutateurs, choix, texte, couleurs, curseurs). Les modifications sont enregistrées dans `web-props.json` et envoyées au moteur. Les fonds d'écran Web et de scène s'arrêtent pendant que les fenêtres les couvrent.

**Fichiers de configuration.** Exportez les paramètres d'écriture, les profils de widgets, les listes de lecture, les favoris et la liste des bibliothèques dans un fichier JSON ; L'importation les charge et signale les médias manquants.

**Diagnostics.** `studio.log`, `crash.log` et `glass.log` se trouvent dans `%LOCALAPPDATA%\RustyWallpaper` ; Les préférences contiennent un **dossier de journal ouvert** et le référentiel contient des formulaires de bogues et de problèmes de fonctionnalités.

</details>

### Nouveau dans la version 0.5.3

- Preferences possède un rail de catégories dans le style RustyFiles : Apparence, Playback, Desktop, Automation, Paramètres avancés et About, chacun avec des pages et des cartes. Le champ de recherche dans le rail trouve un paramètre par son nom ou sa description et accède à la carte.
- Performance affiche uniquement les chiffres, les graphiques et le coût en direct. Les molettes de lecture ont été déplacées vers Preferences > Playback > Fréquence d'images, taille et mémoire, et les règles de pause vers Preferences > Pause.
- La page Displays défile à nouveau jusqu'à ses commandes inférieures.
- Faire glisser un fond d'écran sur un écran met en surbrillance l'affichage sous le pointeur, et un fond d'écran jamais affiché auparavant s'applique dès le premier dépôt.

### Nouveau dans la version 0.5.2

- L'ensemble du studio parle 12 langues : turc, allemand, espagnol, français, portugais brésilien, russe, chinois simplifié et traditionnel, japonais, hindi, malayalam et gujarati. Il suit le `language` de `look.json`, puis le `--lang`, puis le Windows ; les langues inconnues reviennent à l'anglais.
- Le studio suit le `look.json` de rustyfiles : thème et couleurs, accent, taille de police et de texte, langue, matériau des fenêtres et HyperGlass. Sans fichier, il lit toujours un ancien RustyFiles `settings.toml`. Windows 10 2004 et versions ultérieures sont pris en charge, avec une fenêtre solide où Mica n'est pas disponible.
- Les fonds d'écran Web et de scène s'arrêtent pendant que les fenêtres les couvrent, et une sortie entièrement couverte n'avance aucune image. Les moniteurs visibles dans un moteur de rendu partagent un décodage et une seule avance.
- La languette de verre sélectionnée obtient une lentille plus claire et reste à plat lorsque la fenêtre est agrandie.
- Les copies plus légères codent avec une priorité inférieure à la normale sur la moitié des cœurs, et une confirmation apparaît avant qu'une copie ne soit effectuée lorsque cela est demandé.
- Le coût en direct indique le processeur et la mémoire privée du moteur en tant que part de ce PC, avec la RAM totale et le nombre de cœurs.
- Diagnostics : `studio.log`, `crash.log` et `glass.log`, un bouton Ouvrir le dossier du journal et des formulaires de bogues et de fonctionnalités GitHub.
- La détection du shell classique Windows 10 est corrigée, donc un Progman qui a perdu son DefView compte toujours comme le shell.
- Le README a une nouvelle page d'accueil avec un logo, des captures d'écran et des faits saillants, traduits dans les 12 langues.

### Nouveautés de 0.5.1

- La pilule de la barre de titre indique pourquoi le fond d'écran est en pause (« En pause · Plein écran sur cet affichage », « En pause · En pause par règle d'application ») et répertorie chaque affichage en survol.
- Les vignettes de la bibliothèque portent un type de badge (Vidéo, Scène, Web, GIF, Image) avec la taille du fichier au survol.
- **Ctrl+K** ouvre la palette de commandes à côté de **Ctrl+Shift+P** ; taper le nom d'un fond d'écran le répertorie et Entrée l'applique. Ajoute Aller aux écrans et Couper/réactiver les sons.
- La suppression ou l'effacement d'une liste de lecture, la suppression d'un élément de la liste de lecture et la réinitialisation des paramètres par défaut laissent un toast avec une annulation pendant six secondes.
- Sur la page Affichages, la carte Fonds d'écran au-dessus de la carte peut être déplacée : déposez un fond d'écran sur un moniteur pour lui donner cet affichage.
- Les performances s'ouvrent avec une carte de coût Live : le propre processeur du moteur est échantillonné toutes les 2 s sous forme de barre au cours de la dernière minute, et le préréglage de qualité pris en charge par ce niveau de PC en un seul clic.
- Une bibliothèque vide invite à un dépôt au lieu de devenir vide.

<a id="benchmarks"></a>
## Benchmarks

Mesuré le 25/12/2026 sur cette machine : **i7-7700K, GTX 1080, 16 Go de RAM, trois écrans couvrant 5040×1920**. Chaque analyse s'est installée avant un échantillon de 10 s. Le CPU est la part d'un cœur ; la mémoire est constituée d'octets privés.

| Charge de travail, trois sorties | Processeur RustyWallpaper | RustyWallpaper Mo privé | Processeur frame-rust 2.3.3 | frame-rust Mo privé |
|---|--:|--:|--:|--:|
| Vidéo 4K | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| Scène animée `.pkg` à 2 couches | 2.7 / 2.7% | 157 | 1.4 / 1.6% | 149 |
| Scène `.pkg` statique à 2 couches | 0.4 / 0.6% | 147 | 0.0 / 0.3% | 145 |

- Deux exécutions chacune. La ligne vidéo de frame-rust utilise sa `libmpv-2.dll` fournie (libmpv 2.7), moteur `gpu-next-zero-copy`, décodage matériel sur les trois sorties : 16.9 % et 1877 Mo privés, contre 12.0-12.4 % et 272-273 Mo ici.
- Les deux garent une scène fixe après sa première image : une peinture, un GPU inactif, un jeu de travail coupé, puis plus rien jusqu'à ce que quelque chose change. frame-tools attend les événements ; ce moteur se réveille deux fois par seconde pour regarder.

<details>
<summary><b>Chaque mesure et comment elle a été prise</b></summary>

Mêmes scènes, fonctionnant sur mémoire privée (30 ips, 3 sorties) :

| Programme | Espace de travail Mo | Privé Mo |
|---|---|---|
| Moteur RustyWallpaper, `.pkg` animée | 19 / 20 | 157 |
| Moteur RustyWallpaper, `.pkg` fixe | 4.6 | 147 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` animée | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` fixe | 2 / 4 | 145 |

Scène réelle Wallpaper Engine : "Stray Feline" (Atelier 3085606089 : 13 calques, 2 effets, 2 systèmes de particules, 1 marionnette, 8 scripts), 30 fps, 70 s réglés, puis 5 échantillons de 8 s, médiane (plage) :

| Programme | Écrans (résolution) | CPU (% d'un cœur) | Espace de travail Mo | Privé Mo |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| Moteur RustyWallpaper | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| Moteur RustyWallpaper | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- Les deux couvrent tous les écrans par défaut. Les lignes à un écran utilisent le réglage propre à chaque moteur : frame-rust `--monitor`, ce moteur `behavior.only_output` = `"primary"` (l'option de sortie unique du studio, qui accepte aussi l'identifiant stable d'un écran). Un nom sans correspondance retombe sur toutes les sorties. frame-tools tournait avec `--fps 30 --no-pause --mute`, ce moteur à ses 30 fps par défaut.
- L'attente réglée est importante pour l'ensemble de travail : ce moteur l'ajuste après le démarrage, puis toutes les 60 s, donc un échantillon pris 12 s après le lancement lit son ensemble de travail de pré-ajustage (191-195 Mo sur trois écrans) plutôt que ses 37-40 Mo constants.
- Les gammes de processeurs sont larges et se chevauchent ; les écarts entre les deux moteurs se situent à l'intérieur de la répartition d'une séquence à l'autre de cette scène. La mémoire privée est proche : après la première image d'une nouvelle scène, ce moteur récupère ses déchets de script et coupe l'ensemble de travail (comme le fait frame-tools au chargement). Cela a fait passer le chiffre à trois écrans de 299-301 Mo à 290-294 Mo contre 289-294 Mo pour le frame-tools ; le chiffre sur un seul affichage n'a pas bougé (259 avant et après), donc considérez le gain sur trois affichages comme petit. Un écran : 260 Mo contre 254 pour le frame-tools.
- Wallpaper Engine lui-même (`wallpaper64.exe`) n'est pas installé ici, sa ligne ne peut donc pas être mesurée. Le README de frame-rust place la même scène sur un Ryzen 9 8945H / Radeon 780M en 1080p30 (une autre machine) à 44.9 Mo d'espace de travail / 226.0 Mo privés pour frame-rust et 202.3 / 308.6 Mo pour Wallpaper Engine.

</details>

## Utilisation

- **Ajoutez des fonds d'écran** avec **+ Ajouter** ou en déposant des fichiers ou des dossiers sur la fenêtre.
- **Appliquer** place le fond d'écran sélectionné à l'écran. Chaque écran peut avoir son propre fond d'écran ou une liste de lecture ; Les modes Clone et Span fonctionnent également.
- <kbd>Win</kbd>+<kbd>T</kbd> ouvre le sélecteur de fond d'écran plein écran depuis n'importe où. L'icône de la barre d'état ramène le studio.
- **Préférences :** transition en fondu enchaîné ou en cercle, vitesse, ajustement, cinq réglages visuels, audio, règles de limitation et de pause en fps, fond d'écran jour/nuit, couleur d'accentuation, vérification du démarrage et de la mise à jour.
- **Extras :** 31 widgets de bureau, propriétés utilisateur de scène modifiées dans l'Inspecteur, une copie "légère" ffmpeg pour les vidéos surdimensionnées, des préréglages de qualité et des compteurs en direct sur la page Performance.
- La vérification des mises à jour ne signale qu'une version plus récente ; rien ne se télécharge ou ne s'installe tout seul.

## Limites

- Pas d'atelier ni de navigateur communautaire ; partager une configuration signifie envoyer les fichiers multimédias avec un fichier de configuration exporté.
- Les projets Wallpaper Engine de type application ne s'exécutent pas ; les projets Web et de scène le font.
- Construit et testé sur Windows 11 x64. Sur Windows 10, le studio revient au look Solid et n'a pas encore fonctionné sur du vrai matériel Windows 10.

<a id="under-the-hood"></a>
## Sous le capot

<details>
<summary><b>Clavier</b></summary>

| Clés | Action |
|---|---|
| <kbd>Win</kbd>+<kbd>T</kbd> | Sélecteur de papier peint, de n'importe où ; <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> fonctionne également lorsqu'une autre application possède Win+T |
| <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> ou <kbd>F1</kbd> | Palette de commandes (fonds d'écran et commandes de studio) |
| <kbd>/</kbd> | Concentrer la recherche dans la bibliothèque (en dehors d'un champ de texte) |
| <kbd>Space</kbd> | Mettre en pause ou reprendre la lecture du fond d'écran (en dehors d'un champ de texte) |
| <kbd>Esc</kbd> | Fermez la palette, un menu ou une boîte de dialogue et effacez le champ de recherche |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>Enter</kbd> | Déplacer et choisir dans la palette de commandes |

</details>

<details>
<summary><b>Disposition du projet</b></summary>

| Chemin | Ce qu'il contient |
|---|---|
| `src/` | Le studio : la fenêtre GPUI (`studio.rs`), les pages et champs (`ui/`), les 12 traductions UI (`i18n.rs`, `i18n/`), le lecteur `look.json` et le moteur client |
| `vendor/litewall/` | Le moteur : contrôleur `runtime/`, règles partagées `core/` (ajustement, pause, playlists, widgets), hôte de bureau et sondes `win/`, décodeur `media/` Media Foundation et présentateur D3D11 |
| `vendor/frame-rust/` | Caisses vendues pour les scènes et les fonds d'écran Web : `scene`, `render`, `script`, `audio`, `pkg`, `web` |
| `tools/`, `installer/` | `package_addon.py` crée le zip de version ; `make_installer.py` et `rustywallpaper.iss` créent l'exe d'installation |
| `release/identity.json` | URL de référentiel et de vérification des mises à jour compilées dans le moteur |

</details>

<details>
<summary><b>Variables d'environnement</b></summary>

| Variable | Effet |
|---|---|
| `RUSTYFILES_LOOK` | Chemin du `look.json` à suivre ; rustyfiles le définit lorsqu'il lance le module complémentaire |
| `RUSTYWALLPAPER_ENGINE` | Chemin de l'exe du moteur que le studio démarre (par défaut : à côté de l'exe du studio) |
| `RW_PAGE` | Page sur laquelle le studio s'ouvre : `0` installé, Listes de lecture `1`, Préférences `2`, Performances `3` |
| `RW_DEBUG` | Journalisation du débogage : timings par image du moteur et lignes supplémentaires dans `studio.log` |
| `RUST_LOG` | Filtre de journal pour le studio (`off`, `error`, `warn`, `info`, `debug`, `trace`) |
| `RUSTYFILES_GLASS_STATS` | Lignes de statistiques HyperGlass (active également la journalisation du débogage) |
| `RW_STUDIO_ALLOW_MULTI` | Autoriser un deuxième processus en studio |

</details>

<details>
<summary><b>Comment c'est fabriqué</b></summary>

Le studio est un programme Rust dessiné avec GPUI via gpui-kit. Le moteur est un programme Rust distinct que le studio démarre et pilote via un canal local. GitHub Actions crée à la fois les binaires et exécute les tests de base et les tests de l'hébergeur Web à chaque poussée ; une balise crée le zip et le programme d'installation et les attache à la version.

Les benchmarks sont des courses mesurées sur la machine nommée ci-dessus. Les lignes frame-rust proviennent du propre binaire `frame-tools` de frame-rust sur la même boîte ; la ligne Wallpaper Engine est extraite du README de frame-rust, comme l'indique la note Benchmarks.

</details>

## Statut

0.5.3 est la version actuelle. Construit et testé sur Windows 11 x64 ; sur Windows 10, le studio revient à une fenêtre solide et n'a pas encore été exécuté sur le matériel Windows 10. Les rapports de bogues et les demandes d'extraction sont les bienvenus.

<a id="build"></a>
## Compilation

```
cargo build --release
```

Produit `rustywallpaper.exe` (le studio, paquet racine) et `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.3` construit l'exe d'installation à partir de ces deux binaires (demande Inno Setup 6) ; `python tools/package_addon.py` construit le zip. `--selector`, `--resident`, `--export-setup` et `--import-setup` sont les options du studio ; `rustywallpaper-engine.exe --status` affiche la version et l'état, `--help` liste les commandes du moteur.

## Communauté

Des questions, des idées, ou un fond d'écran à montrer : [rejoins le Discord](https://discord.gg/tz42eZyNtD).

Vous voulez changer quelque chose vous-même ? [CONTRIBUTING.md](CONTRIBUTING.md) contient le build, les tests et les règles de pull request. Vous utilisez un agent de codage IA ? Pointez-le d'abord sur [AGENTS.md](AGENTS.md).

## Merci

[RustyFiles](https://github.com/gelenmedya/rustyfiles) définit le look : la palette, les lavis HyperGlass et la règle `look.json`. Le [GPUI](https://gpui.rs) de l'éditeur Zed dessine le studio, et le [gpui-kit](https://github.com/longbridge/gpui-kit) fournit ses contrôles. Les caisses vendues par [frame-rust](https://github.com/aliumutidiz/frame-rust) ajoutent des scènes, SceneScript, l'audio de la scène, la lecture `.pkg`, le moteur de rendu wgpu et les fonds d'écran Web ; leurs licences sont en `THIRD_PARTY_NOTICES.md`. Construit avec [windows-rs](https://github.com/microsoft/windows-rs) et d'autres caisses répertoriées dans le fichier de verrouillage.

## Licence

MIT ; voir `LICENSE`. Les crates portés et leurs licences sont listés dans `THIRD_PARTY_NOTICES.md`.
