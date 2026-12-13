# A Aventura de Ren!

> **Para o Rick, com carinho — amigo secreto do servidor dos programadores.**

Um jogo de exploração tranquila, em pixel art e visão de cima, sobre Ren: um garotinho de
dez anos que mora numa fazenda com os tios e quer conhecer tudo o que Deus fez.

Não tem pressa, não tem inimigo, não tem fome. Tem trigal balançando com o vento, ipê florido
na beira da estrada, vira-lata caramelo correndo atrás, galinha ciscando, vaca no pasto e um
mundo enorme para descobrir. É um jogo para abrir quando o dia pesar.

Projeto indie, gratuito e livre, distribuído sob a GNU GPL versão 3 ou posterior.

## O que tem no jogo

- **Um mundo enorme, gerado por uma semente.** São 2048×2048 tiles, 4 milhões de pedacinhos de
  chão, com rios de verdade, lagoas, cachoeiras, praia, serra, estradas de terra e pontes.
  A mesma semente gera o mesmo mundo em qualquer computador.
- **Biomas de roça brasileira.** Campos floridos, cerrado dourado com cupinzeiros, mata
  fechada com cogumelos e samambaias, Serra das Araucárias, rochedos, brejo com taboa e praia
  com coqueiros. O nome da região aparece quando o Ren entra nela.
- **Lugares para visitar.** A igrejinha, o cruzeiro no morro, o moinho, a casa da vó, o sítio
  do pastor, oratórios na beira da estrada, o Jequitibá Ancião, o bosque dos ipês, o bambuzal,
  o campo dos ventos e mais, cada um com nome próprio em cada mundo.
- **A fazenda dos tios.** A casa onde o Ren dorme, o poço, o paiol, a horta, o galinheiro, o
  pasto, o varal da Tia Cida, o balanço na mangueira e o trigal cercado.
- **Coisas para fazer.**
  - cortar árvore e juntar madeira;
  - arar a terra, plantar trigo, milho, cenoura e abóbora, regar e colher;
  - cavar atrás de achados: minhoca, batata, moeda antiga, cristal...;
  - ordenhar as vacas num minigame de ritmo;
  - dar grãos às galinhas e pegar os ovos no dia seguinte;
  - fazer carinho na gata Paçoca e no cachorro Pipoca, que vai atrás do Ren pelo mundo;
  - pegar os tesouros que brilham pelo chão.
- **Missões do dia.** Três missões novas a cada manhã, com recompensa. As sementes de cenoura
  e de abóbora só vêm delas.
- **Dia e noite.** O sol se põe, os vaga-lumes acendem, e dormir na casa dos tios passa a
  noite, faz a horta crescer e salva o jogo.
- **Trilha sonora feita por código.** Três temas originais, tocados ao vivo pelo próprio jogo:
  - a Canção do Ren no menu;
  - a Cantiga do Trigal de dia, com viola caipira, assobio, chocalho e passarinhos;
  - uma cantiga de ninar à noite, com caixinha de música, grilos e um arranjo de "Noite Feliz"
    (Franz Gruber, 1818, domínio público).
  A música muda devagar quando o dia vira noite.
- **Vários mundos.** Pelo menu dá para criar quantos mundos quiser, com ou sem semente
  escolhida, e voltar a qualquer um deles.
- **Leve.** Roda liso até num Celeron com gráfico integrado.

## Como jogar

| Tecla | O que faz |
| --- | --- |
| WASD ou setas | o Ren anda |
| Shift | o Ren trota |
| F ou Espaço | interage: abre porteira, corta, ara, planta, rega, cava, colhe, ordenha, faz carinho, dorme |
| E ou Tab | abre a bolsa |
| 1 a 4 ou rodinha do mouse | escolhe o item da hotbar |
| Esc | pausa |
| F11 | tela cheia |

A bolsa tem 10 espaços, e os 4 primeiros formam a hotbar. O Ren começa com machado, enxada,
regador, pão, pá e algumas sementes. A dica "F ..." flutua sobre o que dá para fazer na frente
dele. A horta só cresce nos dias em que foi regada.

## Baixar e abrir

Os pacotes prontos para Windows, macOS e Linux ficam na página de
[Releases](https://github.com/AnThophicous/a-aventura-de-ren/releases). O jogo é portátil:
basta descompactar e abrir, sem instalar nada.

- **Windows:** abra `A Aventura de Ren.exe`. Se o Windows avisar que protegeu o computador,
  clique em "Mais informações" e depois em "Executar assim mesmo".
- **macOS:** o jogo não tem assinatura da Apple. Na primeira vez, clique com o botão direito
  em `A Aventura de Ren.app`, escolha "Abrir" e confirme. Há pacotes para Apple Silicon e para
  Intel.
- **Linux:** descompacte e rode `./a-aventura-de-ren`. Funciona em Wayland e em X11.

## Os mundos e a semente

Cada mundo fica numa pasta própria, com dois arquivos de texto que abrem até no Bloco de Notas:

- `mundo.aadrm`, o mapa inteiro;
- `progresso.aadrp`, o diário do Ren: dia, hora, bolsa, horta, bichos, missões e tudo o que
  ele mudou no mapa.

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

O jogo não grava nada fora dessa pasta.

## Por dentro

- Escrito em Rust, sem motor de jogo. A janela usa winit e softbuffer; todo o resto é código
  próprio: gerador de mundo, formatos de arquivo, fonte em pixel com acentos, desenho dos
  sprites e do cenário, e regras do jogo.
- A arte é desenhada por código ao abrir o jogo, numa paleta própria de roça. A tela tem
  480×270 pixels e é ampliada só em passos inteiros, para o pixel ficar nítido.
- O chão é pintado em blocos guardados na memória, e só o que aparece na tela é redesenhado
  a cada quadro.
- A música é sintetizada em tempo real com cpal: viola em Karplus-Strong, flauta, pad, caixinha
  de música e um reverb leve, gastando cerca de 3% de um núcleo de um Celeron. Sem placa de som,
  o jogo segue em silêncio.
- O código segue Clean Code e Clean Architecture, em camadas: domínio, aplicação,
  infraestrutura e apresentação.

## Compilar

Com o [Rust](https://rustup.rs) 1.88 ou mais novo:

```sh
cargo run --release
```

No Linux, o som usa o ALSA. Se a compilação reclamar dele, instale o pacote de
desenvolvimento do ALSA da sua distribuição (`libasound2-dev`, `alsa-lib-devel` ou similar).

## Licença

[GNU GPL versão 3 ou posterior](LICENSE). Pode jogar, estudar, mudar e compartilhar, desde
que o código continue livre.
