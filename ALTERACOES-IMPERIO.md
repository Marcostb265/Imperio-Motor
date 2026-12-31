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

Os nomes internos (`larp_runtime`, variáveis `LARP_*`, `lmb.toml`) mantêm-se, porque o jogo convertido,
as definições e a cache dependem deles.

Código desta versão: https://github.com/Marcostb265/Imperio-Motor, etiqueta `v0.9.1-imperio.2`.
