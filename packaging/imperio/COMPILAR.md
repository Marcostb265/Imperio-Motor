# Compilar o pacote completo

Windows 64 bits, com o Rust de `rust-toolchain.toml`, as ferramentas de C++ do Visual Studio e o SDK do Windows
(`rc.exe` no `PATH`, para o ícone e os dados do launcher). Antes: `git submodule update --init tools/larp-baker/vendor/libdeflate`.

Alvo de todas as peças: `--locked --target x86_64-pc-windows-msvc`.

| Peça | Pasta | Comando | `RUSTFLAGS` |
|---|---|---|---|
| `larp_runtime.dll` | raiz | `cargo build --profile dist -p larp --lib` | `-C target-cpu=x86-64-v3` |
| `larp_runtime_znver5.dll` | raiz | `cargo build --profile release-znver5 -p larp --lib` | `-C target-cpu=znver5` |
| `larp-shader-baker.exe` | raiz | `cargo build --profile dist -p larp-shader-baker` | `-C target-cpu=x86-64-v3 -C target-feature=+crt-static` |
| `larp-convert`, `scarlett-gut`, `larp-baker` | `tools/<nome>` | `cargo build --release` | `-C target-feature=+crt-static` |
| `larp_hal.dll` | `tools/larp-hal` | `cargo build --release --features full-sga157` | `-C target-feature=+crt-static` |
| `larp-launcher.exe` | `launcher` | `cargo build --release -p larp-launcher` | `-C target-feature=+crt-static` |

A HAL precisa de `NVI_EXTRA_PLAN` com o ficheiro criado por `scarlett-gut patch ... --plan-out`, a partir da tua cópia
do jogo. Os argumentos são os que `tools/larp-convert` usa. Se a HAL mudar, atualiza `HAL_SHA` em
`tools/larp-convert/src/main.rs` e compila o `larp-convert` outra vez.

Na versão publicada usou-se também `--remap-path-prefix`, para não incluir os caminhos das pastas do PC.

O `montar.pl` junta as peças aos ficheiros de terceiros do pacote original, sem os alterar, e cria o
`release-manifest.json` com a impressão digital de cada ficheiro.
