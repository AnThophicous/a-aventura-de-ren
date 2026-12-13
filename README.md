# A Aventura de Ren!

Um jogo de exploração tranquila, em pixel art e visão de cima, sobre Ren: um garotinho de
dez anos que mora numa fazenda com os tios e quer conhecer tudo o que Deus fez.

Projeto indie, gratuito e livre, distribuído sob a GNU GPL versão 3 ou posterior.

## Como jogar

| Tecla | O que faz |
| --- | --- |
| WASD ou setas | o Ren anda |
| Shift | o Ren trota |
| F11 | tela cheia |

A imagem é desenhada em 480×270 e ampliada só em passos inteiros, para o pixel ficar nítido em
qualquer monitor. O chão é desenhado em blocos guardados na memória e só o que aparece na tela é
redesenhado a cada quadro, o que deixa o jogo leve até em computador fraco.

Se o arquivo do mundo estiver com algum problema, o jogo mostra a linha com defeito e espera:
conserte o arquivo e aperte Enter para tentar de novo.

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
