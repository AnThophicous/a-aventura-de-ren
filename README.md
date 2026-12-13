# A Aventura de Ren!

Um jogo de exploração tranquila, em pixel art e visão de cima, sobre Ren: um garotinho de
dez anos que mora numa fazenda com os tios e quer conhecer tudo o que Deus fez.

Projeto indie, gratuito e livre, distribuído sob a GNU GPL versão 3 ou posterior.

## O mundo e a semente

Cada mundo nasce de uma semente. A mesma semente gera o mesmo mundo em qualquer sistema; só a
fazenda dos tios, onde o Ren começa, é igual em todos os mundos.

O mundo inteiro fica guardado em `mundo.aadrm`, um arquivo de texto que abre até no Bloco de Notas:

| Sistema | Pasta |
| --- | --- |
| Windows | `%APPDATA%\A Aventura de Ren` |
| macOS | `~/Library/Application Support/A Aventura de Ren` |
| Linux | `$XDG_DATA_HOME/a-aventura-de-ren` (em geral, `~/.local/share/a-aventura-de-ren`) |

- Para ganhar um mundo novo, apague o arquivo.
- Para jogar numa semente escolhida, troque a linha `semente:` por números ou palavras e abra o
  jogo de novo.

O jogo é portátil: não tem instalador e não grava nada fora dessa pasta.

## Compilar

Com o [Rust](https://rustup.rs) 1.88 ou mais novo:

```sh
cargo run --release
```
