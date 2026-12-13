# A Aventura de Ren!

Um jogo de exploração tranquila, em pixel art e visão de cima, sobre Ren: um garotinho de
dez anos que mora numa fazenda com os tios e quer conhecer tudo o que Deus fez.

Projeto indie, gratuito e livre, distribuído sob a GNU GPL versão 3 ou posterior.

## Como jogar

| Tecla | O que faz |
| --- | --- |
| WASD ou setas | o Ren anda |
| Shift | o Ren trota |
| F ou Espaço | interage: abre porteira, corta, ara, planta, rega, cava, colhe, dorme |
| E ou Tab | abre a bolsa |
| 1 a 4 ou rodinha do mouse | escolhe o item da hotbar |
| Esc | pausa |
| F11 | tela cheia |

A bolsa tem 10 espaços, e os 4 primeiros formam a hotbar. O Ren começa com machado, enxada,
regador, pão, pá e algumas sementes. A horta só cresce nos dias em que foi regada; dormir na
casa dos tios passa a noite e salva o jogo.

A imagem é desenhada em 480×270 e ampliada só em passos inteiros, para o pixel ficar nítido em
qualquer monitor. O chão é desenhado em blocos guardados na memória e só o que aparece na tela é
redesenhado a cada quadro, o que deixa o jogo leve até em computador fraco.

## Os mundos e a semente

Cada mundo nasce de uma semente. A mesma semente gera o mesmo mundo em qualquer sistema; só a
fazenda dos tios, onde o Ren começa, é igual em todos os mundos. No menu dá para criar quantos
mundos quiser, com ou sem semente escolhida.

Cada mundo fica numa pasta própria, com dois arquivos de texto que abrem até no Bloco de Notas:

- `mundo.aadrm`, o mapa inteiro;
- `progresso.aadrp`, o diário do Ren: dia, hora, bolsa, horta e tudo o que ele mudou no mapa.

| Sistema | Pasta dos mundos |
| --- | --- |
| Windows | `%APPDATA%\A Aventura de Ren\mundos` |
| macOS | `~/Library/Application Support/A Aventura de Ren/mundos` |
| Linux | `$XDG_DATA_HOME/a-aventura-de-ren/mundos` (em geral, `~/.local/share/a-aventura-de-ren/mundos`) |

- Para recomeçar do primeiro dia no mesmo mundo, apague o `progresso.aadrp`.
- Para outro mundo a partir de uma semente, troque a linha `semente:` do `mundo.aadrm`; o
  mundo renasce e o progresso antigo é deixado de lado.
- Se algum desses arquivos estiver com problema, o jogo mostra a linha com defeito e espera:
  conserte o arquivo e aperte Enter para tentar de novo.

O jogo é portátil: não tem instalador e não grava nada fora dessa pasta.

## Compilar

Com o [Rust](https://rustup.rs) 1.88 ou mais novo:

```sh
cargo run --release
```
