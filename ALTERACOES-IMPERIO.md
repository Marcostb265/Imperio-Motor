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

Os nomes internos (`larp_runtime`, variáveis `LARP_*`, `lmb.toml`) mantêm-se, porque o jogo convertido,
as definições e a cache dependem deles.

Código desta versão: https://github.com/Marcostb265/Imperio-Motor, etiqueta `v0.9.1-imperio.3`.
