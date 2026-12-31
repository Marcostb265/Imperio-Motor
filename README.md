# Motor Imperio

Versão modificada do [Larp More Better](https://github.com/larp-more-better/larp-more-better) v0.9.1, usada pelo launcher [Imperio](https://github.com/Marcostb265/Vilocity).

**Não é um motor feito de raiz nem um produto oficial do projeto Larp.** Quase todo o código é dos autores originais, indicados em [CREDITS.md](CREDITS.md) e [THIRD-PARTY.txt](packaging/frontier-launcher/THIRD-PARTY.txt). O README original está em [README-LARP.md](README-LARP.md).

## O que muda

Um ecrã de carregamento novo, com percentagem, contagem e tempo que falta, e o nome Imperio no menu dentro do jogo e no título da janela. A lista completa está em [ALTERACOES-IMPERIO.md](ALTERACOES-IMPERIO.md).

## Instalar

No Imperio, abre **Arranque > Motor > Mudar** e carrega em **Descarregar**. Precisas de ter o Larp 0.9.1 instalado. O Larp continua no PC e podes voltar a ele no mesmo menu.

Este projeto não inclui ficheiros do jogo. Tens de ter a tua própria cópia.

Testado num PC com uma RTX 4060. Noutras placas gráficas ainda não foi testado.

## Problemas

Escreve nas [Issues do Imperio](https://github.com/Marcostb265/Vilocity/issues). Não incomodes o projeto Larp com problemas deste motor: confirma primeiro se também acontecem com o Larp original.

## Compilar

Windows 64 bits, com o Rust indicado em `rust-toolchain.toml` e as ferramentas de C++ do Visual Studio:

```powershell
$env:RUSTFLAGS='-C target-cpu=x86-64-v3'
cargo build --profile dist --locked --target x86_64-pc-windows-msvc -p larp --lib
```

O resultado é `larp_runtime.dll`. A versão publicada usa também `--remap-path-prefix`, só para não incluir os caminhos das pastas do PC onde foi compilada.

## Licença

GPL-3.0-or-later, a mesma do original. Ver [LICENSE](LICENSE).
