# Motor Imperio

Versão modificada do **Larp More Better v0.9.1**
(https://github.com/larp-more-better/larp-more-better, commit `8e9044a022072158ce0f7ff0b7ecd2151727cf10`).

Licença: GPL-3.0-or-later, a mesma do original (ver `LICENSE`). Os autores originais
estão em `CREDITS.md` e `packaging/frontier-launcher/THIRD-PARTY.txt`, que se mantêm sem alterações.
O Motor Imperio não é um produto oficial do projeto Larp.

## Alterações (31/12/2026)

- `crates/larp-ingame-ui/src/prewarm.rs`: ecrã de carregamento do Imperio, com percentagem, contagem e tempo
  que falta. Só aparece em lotes de 10 ou mais, para um "0 / 1" parado nunca tapar o jogo.
- `crates/larp-ingame-ui/src/paint.rs`: o menu dentro do jogo e os avisos dizem Imperio.
- `crates/larp-gpu/src/host.rs`: o texto de desempenho no título da janela diz Imperio.
- `locales/pt-BR.json`: textos do carregamento.
- `launcher/`: nome, ícone e textos do Imperio; as atualizações e os relatórios de erros usam as páginas do Imperio, e só o pacote completo conta como atualização.
- `tools/larp-convert`: aceita a HAL compilada a partir deste código (só muda a impressão digital esperada).
- `launcher/distribution/README.txt`: instruções do Imperio.
- `NOTICE.md`: direitos de autor das alterações.
- `README.md`: apresentação deste projeto. O original passou para `README-LARP.md`.
- `crates/larp-gpu/src/overlay/ingame/tests.rs` e `crates/larp-ingame-ui/tests/prewarm_shots.rs`: testes do ecrã novo.

## Alterações da versão 0.9.1-3 (31/12/2026)

- `crates/larp-ui/src/pt.rs`: textos em português dos menus F9 e F10. As opções guardadas mantêm os nomes originais.
- `crates/larp-ui/src/theme.rs`: cores do Imperio nos menus dentro do jogo.
- `crates/larp-ui/src/views.rs`: os menus escrevem o texto traduzido.
- `crates/larp-ingame-ui/src/paint.rs`: cabeçalho do Imperio no F10. O F9 mostra o cartão com gráfico, tempos e memória;
  a opção clássica passa a ser a barra simples.
- `crates/larp-ingame-ui/src/settings.rs`: a pesquisa do menu também encontra os nomes em português.
- Testes atualizados para o novo desenho; `crates/larp-ingame-ui/tests/menu_shots.rs` desenha os menus sem o jogo.

## Alterações da versão 0.9.1-7 (02/01/2027)

- O jogo preparado passa a chamar-se `MotorImperio.exe` (antes `larp.exe`): `tools/larp-convert/src/manifest.rs`,
  `tools/larp-convert/src/launch.rs` e `launcher/apps/larp-launcher/src/native_setup/names.rs`. O ficheiro é criado no
  computador de cada pessoa, a partir da sua própria cópia do jogo, e não vem no pacote.
- `native_setup/steps.rs`: o `larp.exe` antigo só é apagado depois de o novo estar criado e confirmado.
- `larp-hle/src/settings/boot.rs`, `apps/larp/src/nvprofile.rs` e os restantes ficheiros do launcher reconhecem os dois
  nomes: um só jogo aberto de cada vez, atualizações, relatórios e perfil da placa NVIDIA.

## Alterações da versão 0.9.1-6 (02/01/2027)

- `crates/larp-ingame-ui/src/prewarm.rs`: ecrã de carregamento novo, com o título Imperio Oficial. Cidade ao pôr do sol
  desenhada por código, com movimento; as janelas acendem com o progresso. Painel com percentagem, tempo que falta e
  dicas. Código do Imperio.
- `crates/larp-ingame-ui/tests/prewarm_shots.rs`: o ecrã novo é testado em seis tamanhos de ecrã.

## Alterações da versão 0.9.1-5 (02/01/2027)

- Mais FPS em processadores Intel com 6 núcleos rápidos e Hyper-Threading (12600K, 13600K, 14400F, 14600K):
  `larp-core/src/thread_policy.rs` e `launcher/apps/larp-launcher/src/frontier.rs` passam de 5 para 8 linhas de
  gravação. Com 5, a divisão da iluminação por vários núcleos nunca era instalada e esse passo ocupava um só núcleo
  cerca de 20 ms por imagem. Num i5-14400F com RTX 4060, a média passou de 34 para 39 FPS. Código do Imperio.
- Placas de 7 a 10 GB: `larp-gpu/src/residency.rs` passa a pedir ao Windows que mantenha os alvos de imagem na memória
  da placa. Antes, mudar o DLSS com o jogo aberto podia deixar o jogo preso a cerca de 10 FPS. Código do Imperio.

## Alterações da versão 0.9.1-4 (02/01/2027)

- `larp-settings-core/src/pipeline.rs` (em `crates/` e em `launcher/crates/`): com DLSS escolhido numa placa sem RTX, o motor
  usa FSR. Antes ficava sem reconstrução de imagem e sem geração de fotogramas. A opção guardada não muda.
- `crates/larp-ui/src/pt.rs`: o aviso novo e um aviso das RTX 40 que ainda estava em inglês.
- Testes atualizados para o novo comportamento, com placas AMD e Intel simuladas.

Correções propostas ao Larp e ainda não incluídas na versão 0.9.1 original. São de quem está indicado, com a mesma
licença, e foram adaptadas a este código. Pedidos em https://github.com/larp-more-better/larp-more-better/pulls.

- FPS que desciam depois de explosões e fogo e só voltavam ao reiniciar: `larp-gpu/src/heapfeed.rs` (Woobin Lee, 1142).
- Som das televisões e dos vídeos aos cortes abaixo de 30 FPS: `larp-hle/src/modules/bink_native.rs` (Everest3111,
  publicada na página do problema 1077).
- Cores dos vídeos iguais às do leitor original do jogo: `bink_native.rs` (sikrohytv125, 1335).
- Saves perdidos com a memória de texturas cheia ("Couldn't save"): `larp-gpu/src/pager.rs` (relaymlg, 884).
- Memória de texturas em placas de 8 GB com geração de fotogramas a 1440p ou mais: `pager.rs` (relaymlg, 885).
- Texturas nítidas à distância com DLSS, FSR ou XeSS, em placas de 12 GB ou mais: `larp-gpu/src/cardmem.rs` e
  `apps/larp/src/native/hooks.rs` (davemathews12, 887).
- Paragem de 2 segundos na primeira superfície molhada com Ray Reconstruction: `larp-gpu/src/rrdecode.rs`
  (sikrohytv125, 1334).
- A opção para desligar a vinheta volta a funcionar: `larp-gpu/src/draw/pc_pass.rs` (Zaxoosh, 1048).
- Toques rápidos em Select ou no touchpad para abrir o mapa: `larp-hle/src/modules/gameinput/overlay.rs`
  (Bruno Magalhães, 1125).
- Mods do VISE e da pasta `bin/mods` encontrados nesta versão do jogo: `apps/larp/src/mods.rs` (Zaxoosh, 1051).

Segundo grupo de correções, também propostas ao Larp e com a mesma licença:

- Falhas e bloqueios: memória gráfica libertada com a placa ainda a usá-la, causa apontada para as falhas da
  RX 9070 XT: `larp-gpu/src/heaps.rs` (BUZZARDGTA, 1371); espera sem fim pela placa gráfica: `fence.rs`
  (BUZZARDGTA, 1413); memória parada que voltava a ser usada sem ser atualizada: `memory.rs` (BUZZARDGTA, 1412);
  consultas gráficas mal fechadas: `list.rs` (BUZZARDGTA, 1414, com base em Sinkleberg e Rssln-0o0).
- RX 6000 a falhar ao entrar no mundo: `host.rs` liga logo no arranque a proteção que o motor só ligava depois da
  primeira falha. Código do Imperio, com base na proposta 874 (davemathews12).
- FPS que desciam com o tempo de jogo: `descriptor.rs` (MoncefAfif, 1346).
- Imagem: dados antigos de buffers em tabelas reutilizadas: `draw.rs` (Misteriouce, 1186); faixa desfocada em
  baixo com Ray Reconstruction em Performance: `upscaler/control.rs` (Zarigis, 1407); fotografias do telemóvel
  cortadas: `list.rs` (ItsJustAGameG, 1274); ordem das listas de atualização de memória: `queue.rs` (Misteriouce, 1184).
- Meteorologia presa no mesmo tempo em jogos guardados com códigos usados: `weather.rs` (Misteriouce, 1182).
- Ecrã: a janela abre no monitor escolhido: `monitor.rs`, `host.rs` e `larp-hle/src/modules/lifecycle.rs`
  (Misteriouce, 1225); resolução 3840x1080 aceite (Misteriouce, 1226); o limite de FPS automático desliga-se de
  facto ao passar para manual: `reflex.rs` (Misteriouce, 1228); o Reflex 2 mantém-se ao reiniciar (Zaxoosh, 1044).
- DualSense: gatilhos soltos com o mapa aberto: `playstation.rs` (BUZZARDGTA, 1369, com base em Ememas07); a saída
  do altifalante muda sem reiniciar: `haptics.rs` (ItsJustAGameG, 1275).
- Blocos de constantes que a placa pode ter escrito já não obrigam o motor a usar o caminho lento:
  `larp-gpu/src/draw/pc_pass/native/bind.rs`. Código do Imperio.
- Testes do motor corrigidos (18 falhavam no original): dois mostravam a falha anterior; os outros estavam errados
  ou desatualizados (`larp-gpu/src/draw/pc_pass/tests`, `indirect.rs`, `descriptor/host/rawviews.rs`).
- `launcher/apps/larp-launcher/src/gui/headless.rs` (novo): `larp-launcher.exe --prepare` prepara o jogo sem abrir janela e escreve o progresso em JSON, para o Imperio o mostrar no painel dele.

Os nomes internos (`larp_runtime`, variáveis `LARP_*`, `lmb.toml`) mantêm-se, porque o jogo convertido,
as definições e a cache dependem deles.

Código desta versão: https://github.com/Marcostb265/Imperio-Motor, etiqueta `v0.9.1-imperio.7`.
