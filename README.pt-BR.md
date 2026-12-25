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
  <b>Português (Brasil)</b> ·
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
  <b>Papéis de parede animados para Windows 10 e 11, criados do zero no Rust.</b><br>
  Vídeo, imagens estáticas, GIFs, páginas da web e cenas Wallpaper Engine atrás dos ícones da área de trabalho.<br>
  Um estúdio para cada tela, 31 widgets de desktop e uma visão ao vivo do que o mecanismo está fazendo.
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>272 MB</h3>memória privada para vídeo 4K em três monitores<br><sub>frame-rust 2.3.3: 1.877 MB</sub></td>
    <td align="center" width="25%"><h3>31</h3>widgets de área de trabalho<br><sub>relógios, hora mundial, equalizador, estatísticas do sistema</sub></td>
    <td align="center" width="25%"><h3>12</h3>idiomas de estúdio<br><sub>Turco, alemão, hindi, malaiala, gujarati e muito mais</sub></td>
    <td align="center" width="25%"><h3>5</h3>tipos de papel de parede<br><sub>vídeo, imagem, GIF, página da web, cena</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="Licença MIT"></a>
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
  <a href="#install"><b>Instalação</b></a> ·
  <a href="#what-it-does"><b>O que isso faz</b></a> ·
  <a href="#screenshots"><b>Capturas de tela</b></a> ·
  <a href="#benchmarks"><b>Benchmarks</b></a> ·
  <a href="#under-the-hood"><b>Sob o capô</b></a> ·
  <a href="#build"><b>Compilação</b></a>
</p>

<a id="install"></a>
## Instalação

> **Necessidades:** Windows 10 (versão 2004 ou mais recente) ou Windows 11, x64 e uma GPU Direct3D 11. Os papéis de parede da Web usam WebView2.

Faça download da [versão v0.5.3](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.3):

| [Instalador](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-setup-x64.exe) | [Zip](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-x64.zip) |
|---|---|
| `rustywallpaper-0.5.3-setup-x64.exe` | `rustywallpaper-0.5.3-x64.zip` |
| Instalação por usuário no `%LOCALAPPDATA%\Programs\RustyWallpaper`, atalho no menu Iniciar, ícone opcional na área de trabalho e uma entrada de desinstalação. Sem direitos de administrador. | Descompacte em qualquer lugar e execute o `rustywallpaper.exe`. Mantenha `rustywallpaper.exe` e `rustywallpaper-engine.exe` juntos; o estúdio liga o motor sozinho. |

> Sua biblioteca e configurações em `%LOCALAPPDATA%\RustyWallpaper` sobrevivem à desinstalação. Os binários não são assinados por código, portanto SmartScreen pode perguntar uma vez.

## Destaques

| Papéis de parede e cenas | Telas e listas de reprodução | Controles de reprodução |
|---|---|---|
| Vídeo, imagens estáticas, GIFs, páginas da web e cenas Wallpaper Engine, em uma biblioteca. Funciona atrás do Explorer e no modo shell do rustyfiles. | Papéis de parede e listas de reprodução por exibição, layouts Clone e Span, um mapa de monitor e um seletor de papel de parede na <kbd>Win</kbd>+<kbd>T</kbd> de qualquer lugar. | 31 widgets de desktop, 4 modos de ajuste, transições, velocidade, áudio, limite de quadro, regras de pausa, papel de parede dia/noite e cor de destaque. |

- **Um estúdio que mostra o estado.** A barra de título indica qual papel de parede está ativo e por que está pausado. Passe o mouse para ver cada exibição.
- **Teclado.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> ou <kbd>F1</kbd> abre a paleta de comandos; <kbd>Win</kbd>+<kbd>T</kbd> abre o seletor de papel de parede em tela cheia.
- **Uma página de desempenho com números reais.** CPU do mecanismo ativo (% de um núcleo), memória, taxa atual, contagem de decodificadores e tempo de atividade, com rastreamento de um minuto e a predefinição que este PC pode suportar.
- **Cópias mais leves para vídeos pesados.** Faça uma cópia ffmpeg menor, reproduza-a no lugar do original e mantenha o original intacto.
- **Cenas realmente editáveis.** Wallpaper Engine As cenas `.pkg` são executadas com suas camadas, efeitos, partículas e scripts; as propriedades do usuário da cena são editadas no Inspetor.
- **Memória em vídeo 4K.** Um vídeo 4K em três monitores usa 272–273 MB de memória privada aqui contra 1.877 MB para o pipeline libmpv da frame-rust; veja [Benchmarks](#benchmarks).
- **Mais controles.** Regras de pausa automática, regras de bateria e sessão remota, programações diurnas/noturnas, reprodução aleatória e repetida de listas de reprodução, exportação e importação de um arquivo de configuração.

<a id="screenshots"></a>
## Capturas de tela

| Widgets | Telas |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets page: active desktop widgets and live previews" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Displays page: monitor map and per-display wallpaper cards" width="100%"> |
| **31 widgets:** relógios, hora mundial, cartões equalizadores, editor de layout e visualizações ao vivo. | **Cada monitor por conta própria:** mapeie o layout, atribua um papel de parede por tela e arraste os papéis de parede para o mapa. |
| **Preferências** | **Desempenho** |
| <img src="docs/screenshots/studio-preferences.png" alt="Preferences page: appearance, playback and lighter copies" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Performance page: live engine trend and playback presets" width="100%"> |
| Cor de destaque, fonte, tamanho do texto, animações, transições, reprodução e cópias mais claras. | Rastreamento ativo de CPU e memória, predefinições de qualidade, taxa de quadros, tamanho de renderização e regulador de qualidade. |

<a id="what-it-does"></a>
## O que isso faz

- **Escolha papéis de parede.** Vídeo, imagens estáticas, GIFs, páginas da web e cenas Wallpaper Engine `.pkg`. Adicione-os com **+ Adicionar** ou solte arquivos ou pastas na janela; eles ficam em `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Aplicar e organizar.** Coloque o papel de parede selecionado na tela com **Aplicar**. Cada tela pode ter seu próprio papel de parede ou lista de reprodução, com os modos **Clone** e **Span** também.
- **Ajuste a reprodução.** Ajustar, preencher, esticar e centralizar; velocidade de reprodução; transições crossfade ou círculo revelador; cinco ajustes visuais; áudio; limite de taxa de quadros; regras de pausa; papel de parede dia/noite; cor de destaque.
- **Use widgets.** 31 widgets de desktop, incluindo relógios, hora mundial e um equalizador. Escolha o layout compartilhado ou o próprio papel de parede e edite a visualização e a posição de um widget.
- **Controle do teclado.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> ou <kbd>F1</kbd> abre a paleta de comandos: digite o nome de um papel de parede e pressione <kbd>Enter</kbd> para aplicá-lo ou escolha um comando de estúdio como **Vá para Preferências** ou **Ativar/desativar sons**. <kbd>Win</kbd>+<kbd>T</kbd> abre o seletor de papel de parede em qualquer lugar.
- **Desempenho.** A página abre com um cartão de custo ao vivo: CPU do mecanismo (% de um núcleo) no último minuto, taxa atual, memória, decodificadores e tempo de atividade, com a predefinição de qualidade que este PC suporta.
- **Cópias mais claras.** Faça uma cópia ffmpeg mais leve para vídeos grandes e reproduza-a.
- **Desfazer erros.** Excluir ou limpar uma lista de reprodução, remover um item da lista de reprodução e redefinir padrões deixa um brinde de desfazer de seis segundos.
- **Mantenha uma configuração portátil.** Atribua papéis de parede, salve uma lista de reprodução, exporte um arquivo de configuração e importe-o para outro PC. A verificação de atualização informa apenas uma versão mais recente; nada é baixado ou instalado sozinho.

<details>
<summary><b>Todos os recursos em detalhes</b></summary>

**Papéis de parede.** Arquivos de vídeo, imagens estáticas e GIFs; páginas da web (`.html` ou uma pasta com `project.json` do tipo `web`); Cenas Wallpaper Engine (um arquivo `.pkg` ou uma pasta de cenas). Cada entrada na biblioteca carrega um crachá e mostra seu tamanho ao passar o mouse.

**Telas e listas de reprodução.** Cada tela recebe seu próprio papel de parede ou lista de reprodução; **Clone** preenche cada tela com um papel de parede e **Span** estende um sobre eles. A página Exibições mapeia cada monitor e lista os cartões de papel de parede; arraste um cartão para um monitor para dar aquele papel de parede. As listas de reprodução são reproduzidas em ordem ou embaralhadas.

**Reprodução.** Modos de ajuste preencher, ajustar, esticar e centralizar; velocidade; transições crossfade ou círculo-reveal e sua duração; cinco ajustes visuais (brilho, contraste, saturação, matiz, nitidez); volume de áudio e mudo; limite de taxa de quadros; regras de pausa para um aplicativo em tela cheia, um aplicativo focado, uma tela coberta, energia da bateria, uma sessão remota e uma programação diurna/noturna.

**Widgets.** 31 widgets de desktop, incluindo relógios, horário mundial, equalizador e estatísticas do sistema. Escolha o layout compartilhado ou um papel de parede próprio, edite as propriedades do widget selecionado com uma visualização ao vivo ao lado do editor, arraste sua posição e bloqueie-os no lugar.

**Desempenho.** Um cartão de custo em tempo real mostra a CPU do mecanismo como uma parcela de um núcleo amostrado a cada 2 s durante o último minuto, memória privada em relação ao total deste PC, taxa atual, contagem de decodificadores, tempo de atividade e a predefinição de qualidade que o nível deste PC suporta.

**Paleta de comandos.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> ou <kbd>F1</kbd> abre-a. Digite para filtrar papéis de parede e comandos: todas as páginas, aplicar, pausar, silenciar, restaurar a área de trabalho, atualizar a biblioteca, a pasta da biblioteca, adicionar papel de parede, modos de ajuste, configuração de animação e redefinir preferências. As teclas de seta se movem, <kbd>Enter</kbd> executa a linha, <kbd>Esc</kbd> fecha.

**Cópias mais claras.** Faça uma cópia ffmpeg menor de um vídeo grande com configurações predefinidas ou personalizadas, reproduza-o no lugar do original e mantenha o original intacto. A codificação é executada com prioridade abaixo do normal em metade dos núcleos e pergunta primeiro quando solicitado.

**Cenas e web.** A cena ou projeto web selecionado lista suas propriedades `project.json` no Inspetor (interruptores, opções, texto, cores, controles deslizantes). As edições são salvas no `web-props.json` e enviadas ao mecanismo. Os papéis de parede da Web e de cenas pausam enquanto as janelas os cobrem.

**Arquivos de configuração.** Exporte configurações de gravação, perfis de widgets, listas de reprodução, favoritos e lista de bibliotecas para um arquivo JSON; A importação os carrega de volta e relata a mídia que está faltando.

**Diagnóstico.** `studio.log`, `crash.log` e `glass.log` ficam em `%LOCALAPPDATA%\RustyWallpaper`; Preferências tem **pasta de log aberta**, e o repositório carrega formulários de problemas de bugs e recursos.

</details>

### Novo em 0.5.3

- Preferences possui um trilho de categoria no estilo RustyFiles: Aparência, Playback, Desktop, Automation, Configurações avançadas e About, cada um com páginas e cartões. A caixa de pesquisa no painel encontra uma configuração pelo nome ou descrição e vai para o cartão.
- Performance mostra apenas os números, os gráficos e o custo ao vivo. Os dials de reprodução foram movidos para Preferences > Playback > Taxa de quadros, tamanho e memória, e as regras de quando pausar para Preferences > Pausar.
- A página Displays rola novamente para os controles inferiores.
- Arrastar um papel de parede para uma tela destaca a tela sob o ponteiro, e um papel de parede nunca mostrado antes é aplicado na primeira gota.

### Novo em 0.5.2

- Todo o estúdio fala 12 idiomas: turco, alemão, espanhol, francês, português brasileiro, russo, chinês simplificado e tradicional, japonês, hindi, malaiala e guzerate. Segue `language` de `look.json`, depois `--lang` e depois Windows; línguas desconhecidas voltam para o inglês.
- O estúdio segue rustyfiles' `look.json`: tema e cores, destaque, fonte e tamanho do texto, idioma, material da janela e HyperGlass. Sem um arquivo, ele ainda lê um RustyFiles `settings.toml` mais antigo. Windows 10 2004 e mais recentes são suportados, com uma janela sólida onde o Mica não está disponível.
- Os papéis de parede da Web e de cenas pausam enquanto as janelas os cobrem e uma saída totalmente coberta não avança nenhum quadro. Monitores visíveis em um renderizador compartilham uma decodificação e um único avanço.
- A aba de vidro selecionada obtém uma lente mais clara e fica plana quando a janela é maximizada.
- Cópias mais claras são codificadas com prioridade abaixo do normal em metade dos núcleos e uma confirmação aparece antes de uma cópia ser feita quando solicitado.
- O custo ao vivo informa a CPU e a memória privada do próprio mecanismo como uma parcela deste PC, com RAM total e contagem de núcleos.
- Diagnóstico: `studio.log`, `crash.log` e `glass.log`, um botão Abrir pasta de log e formulários de bugs e recursos do GitHub.
- A detecção de shell clássico do Windows 10 foi corrigida, então um Progman que perdeu seu DefView ainda conta como shell.
- O README tem uma nova página inicial com logotipo, capturas de tela e destaques, traduzidos para todos os 12 idiomas.

### Novidades da 0.5.1

- A barra de título indica por que o papel de parede está pausado ("Pausado · tela inteira nesta tela", "Pausado · pausado pela regra do aplicativo") e lista cada exibição ao passar o mouse.
- Os blocos da biblioteca usam um emblema tipo (Vídeo, Cena, Web, GIF, Imagem) com o tamanho do arquivo ao passar o mouse.
- **Ctrl+K** abre a paleta de comandos ao lado de **Ctrl+Shift+P**; digitar o nome de um papel de parede o lista e Enter o aplica. Adiciona sons Ir para monitores e ativar/desativar som.
- Excluir ou limpar uma lista de reprodução, remover um item da lista de reprodução e Redefinir padrões deixa um brinde com Desfazer por seis segundos.
- Na página Exibições, o cartão Papéis de parede acima do mapa pode ser arrastado: solte um papel de parede em um monitor para exibir essa exibição.
- O desempenho abre com um cartão de custo ao vivo: a amostra da própria CPU do mecanismo a cada 2 s como um traço de barra no último minuto e a predefinição de qualidade que a camada deste PC suporta com um clique.
- Uma biblioteca vazia convida a uma queda em vez de ficar em branco.

<a id="benchmarks"></a>
## Benchmarks

Medido em 25/12/2026 nesta máquina: **i7-7700K, GTX 1080, 16 GB de RAM, três monitores abrangendo 5040×1920**. Cada corrida foi estabelecida antes de uma amostra de 10 s. CPU é a participação de um núcleo; memória são bytes privados.

| Carga de trabalho, três saídas | CPU RustyWallpaper | RustyWallpaper MB privado | CPU frame-rust 2.3.3 | frame-rust MB privado |
|---|--:|--:|--:|--:|
| Vídeo 4K | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| Cena `.pkg` animada de 2 camadas | 2.7 / 2.7% | 157 | 1.4 / 1.6% | 149 |
| Cena `.pkg` estática de 2 camadas | 0.4 / 0.6% | 147 | 0.0 / 0.3% | 145 |

- Duas execuções de cada. A linha de vídeo do frame-rust usa o `libmpv-2.dll` que vem com ele (libmpv 2.7), backend `gpu-next-zero-copy`, decodificação por hardware nas três saídas: 16.9 % e 1877 MB privados, contra 12.0-12.4 % e 272-273 MB aqui.
- Ambos estacionam uma cena estática após o primeiro quadro: uma pintura, GPU ociosa, conjunto de trabalho cortado e nada até que algo mude. frame-tools aguarda eventos; este motor acorda duas vezes por segundo para olhar.

<details>
<summary><b>Cada medição e como foi feita</b></summary>

Mesmas cenas, trabalhando em memória privada (30 fps, 3 saídas):

| Programa | Working set MB | Privada MB |
|---|---|---|
| Motor RustyWallpaper, `.pkg` animada | 19 / 20 | 157 |
| Motor RustyWallpaper, `.pkg` estática | 4.6 | 147 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` animada | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` estática | 2 / 4 | 145 |

Cena Wallpaper Engine real: "Stray Feline" (Workshop 3085606089: 13 camadas, 2 efeitos, 2 sistemas de partículas, 1 fantoche, 8 scripts), 30 fps, 70 s resolvidos, depois 5 amostras de 8 s, mediana (intervalo):

| Programa | Telas (resolução) | CPU (% de um núcleo) | Working set MB | Privada MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| Motor RustyWallpaper | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| Motor RustyWallpaper | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- Os dois cobrem todas as telas por padrão. As linhas de uma tela usam o ajuste próprio de cada motor: frame-rust `--monitor`, este motor `behavior.only_output` = `"primary"` (a opção de saída única do estúdio, que também aceita a identidade estável de uma tela). Nome sem correspondência cai para todas as saídas. O frame-tools rodou com `--fps 30 --no-pause --mute`, este motor com os 30 fps padrão.
- A espera estabelecida é importante para o conjunto de trabalho: este mecanismo o compensa após a inicialização e depois a cada 60 s, portanto, uma amostra coletada 12 s após o lançamento lê seu conjunto de trabalho de pré-ajuste (191-195 MB em três monitores) em vez de seus constantes 37-40 MB.
- Os intervalos de CPU são amplos e se sobrepõem; as lacunas entre os dois motores estão dentro da propagação corrida a corrida desta cena. A memória privada está próxima: após o primeiro quadro de uma nova cena, este mecanismo coleta seu lixo de script e corta o conjunto de trabalho (como frame-tools faz durante o carregamento). Isso mudou o número de três monitores de 299-301 MB para 290-294 MB contra 289-294 MB do frame-tools; o número do monitor único não se moveu (259 antes e depois), portanto trate o ganho dos três monitores como pequeno. Um monitor: 260 MB contra 254 do frame-tools.
- O próprio Wallpaper Engine (`wallpaper64.exe`) não está instalado aqui, então sua linha não pode ser medida. O README do frame-rust põe a mesma cena num Ryzen 9 8945H / Radeon 780M a 1080p30 (outra máquina) em 44.9 MB de working set / 226.0 MB privados para o frame-rust e 202.3 / 308.6 MB para o Wallpaper Engine.

</details>

## Uso

- **Adicione papéis de parede** com **+ Adicionar** ou soltando arquivos ou pastas na janela.
- **Aplicar** coloca o papel de parede selecionado na tela. Cada display pode ter seu próprio papel de parede ou lista de reprodução; Os modos Clone e Span também funcionam.
- <kbd>Win</kbd>+<kbd>T</kbd> abre o seletor de papel de parede em tela cheia de qualquer lugar. O ícone da bandeja traz o estúdio de volta.
- **Preferências:** transição crossfade ou círculo revelador, velocidade, ajuste, cinco ajustes visuais, áudio, limite de fps e regras de pausa, papel de parede dia/noite, cor de destaque, inicialização e verificação de atualização.
- **Extras:** 31 widgets de desktop, propriedades de usuário de cena editadas no Inspector, uma cópia "leve" ffmpeg para vídeos grandes, predefinições de qualidade e contadores ao vivo na página Performance.
- A verificação de atualização informa apenas uma versão mais recente; nada é baixado ou instalado sozinho.

## Limites

- Sem Workshop ou navegador de comunidade; compartilhar uma configuração significa enviar os arquivos de mídia com um arquivo de configuração exportado.
- Projetos Wallpaper Engine do tipo aplicativo não são executados; projetos de web e cena sim.
- Construído e testado em Windows 11 x64. No Windows 10 o estúdio recorre ao visual Solid e ainda não foi executado no hardware Windows 10 real.

<a id="under-the-hood"></a>
## Sob o capô

<details>
<summary><b>Teclado</b></summary>

| Chaves | Ação |
|---|---|
| <kbd>Win</kbd>+<kbd>T</kbd> | Seletor de papel de parede, de qualquer lugar; <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> também funciona quando outro aplicativo possui Win+T |
| <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> ou <kbd>F1</kbd> | Paleta de comandos (papéis de parede e comandos de estúdio) |
| <kbd>/</kbd> | Concentre a pesquisa na biblioteca (fora de um campo de texto) |
| <kbd>Space</kbd> | Pausar ou retomar o papel de parede em reprodução (fora de um campo de texto) |
| <kbd>Esc</kbd> | Feche a paleta, um menu ou uma caixa de diálogo e limpe o campo de pesquisa |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>Enter</kbd> | Mova e escolha na paleta de comandos |

</details>

<details>
<summary><b>Layout do projeto</b></summary>

| Caminho | O que isso contém |
|---|---|
| `src/` | O estúdio: a janela GPUI (`studio.rs`), páginas e controles (`ui/`), as 12 traduções de UI (`i18n.rs`, `i18n/`), o leitor `look.json` e o cliente do mecanismo |
| `vendor/litewall/` | O mecanismo: controlador `runtime/`, regras compartilhadas `core/` (ajustar, pausar, listas de reprodução, widgets), host e sondas de desktop `win/`, decodificador `media/` Media Foundation e apresentador D3D11 |
| `vendor/frame-rust/` | Caixas vendidas para cenas e papéis de parede da web: `scene`, `render`, `script`, `audio`, `pkg`, `web` |
| `tools/`, `installer/` | `package_addon.py` cria o zip de lançamento; `make_installer.py` e `rustywallpaper.iss` criam o exe de configuração |
| `release/identity.json` | URLs de repositório e verificação de atualização compilados no mecanismo |

</details>

<details>
<summary><b>Variáveis ​​de ambiente</b></summary>

| Variável | Efeito |
|---|---|
| `RUSTYFILES_LOOK` | Caminho do `look.json` a seguir; rustyfiles define quando inicia o complemento |
| `RUSTYWALLPAPER_ENGINE` | Caminho do exe do motor que o estúdio inicia (padrão: ao lado do exe do estúdio) |
| `RW_PAGE` | Página em que o estúdio abre: `0` instalado, listas de reprodução `1`, preferências `2`, desempenho `3` |
| `RW_DEBUG` | Registro de depuração: temporizações por quadro do mecanismo e linhas extras em `studio.log` |
| `RUST_LOG` | Filtro de log para o estúdio (`off`, `error`, `warn`, `info`, `debug`, `trace`) |
| `RUSTYFILES_GLASS_STATS` | Linhas de estatísticas do HyperGlass (também ativa o log de depuração) |
| `RW_STUDIO_ALLOW_MULTI` | Permitir um segundo processo de estúdio |

</details>

<details>
<summary><b>Como é feito</b></summary>

O estúdio é um programa Rust desenhado com GPUI através do gpui-kit. O mecanismo é um programa Rust separado que o estúdio inicia e conduz através de um canal local. GitHub Actions cria binários e executa os testes principais e os testes de host da web em cada push; uma tag cria o zip e o instalador e os anexa à versão.

Os benchmarks são execuções medidas na máquina mencionada acima. As linhas frame-rust vêm do próprio binário `frame-tools` do frame-rust na mesma caixa; a linha Wallpaper Engine é citada no README do frame-rust, como diz a nota de benchmarks.

</details>

## Status

0.5.3 é a versão atual. Construído e testado em Windows 11 x64; no Windows 10 o estúdio volta para uma janela sólida e ainda não foi executado no hardware Windows 10. Relatórios de bugs e solicitações pull são bem-vindos.

<a id="build"></a>
## Compilação

```
cargo build --release
```

Produz `rustywallpaper.exe` (o estúdio, o pacote raiz) e `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.3` monta o exe de instalação a partir desses dois binários (precisa do Inno Setup 6); `python tools/package_addon.py` monta o zip. `--selector`, `--resident`, `--export-setup` e `--import-setup` são as opções do estúdio; `rustywallpaper-engine.exe --status` imprime a compilação e o estado e `--help` lista os comandos do motor.

## Comunidade

Perguntas, ideias ou um papel de parede que valha mostrar? [Entre no Discord](https://discord.gg/tz42eZyNtD).

Quer mudar alguma coisa você mesmo? [CONTRIBUTING.md](CONTRIBUTING.md) possui a construção, os testes e as regras de pull request. Usando um agente de codificação de IA? Aponte para [AGENTS.md](AGENTS.md) primeiro.

## Obrigado

[RustyFiles](https://github.com/gelenmedya/rustyfiles) define o visual: a paleta, as lavagens HyperGlass e a regra `look.json`. [GPUI](https://gpui.rs) do editor Zed desenha o estúdio e [gpui-kit](https://github.com/longbridge/gpui-kit) fornece seus controles. As caixas vendidas em [frame-rust](https://github.com/aliumutidiz/frame-rust) adicionam cenas, SceneScript, áudio de cena, leitura `.pkg`, renderizador wgpu e papéis de parede da web; suas licenças estão em `THIRD_PARTY_NOTICES.md`. Criado com [windows-rs](https://github.com/microsoft/windows-rs) e outras caixas listadas no arquivo de bloqueio.

## Licença

MIT; veja `LICENSE`. Os crates portados e suas licenças estão em `THIRD_PARTY_NOTICES.md`.
