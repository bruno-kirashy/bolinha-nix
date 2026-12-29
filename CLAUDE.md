# Nix em Rust: guia para quem mexe no código (pessoa ou IA)

Bolinha que fica por cima de tudo e reage à voz do app do Claude. Leia este arquivo antes de abrir o código: ele diz onde está cada coisa.
Os nomes no código são em português. A versão em C# é a que está publicada; o comportamento dela é a referência.

## Situação
- **Feito:** desenho, dez cores, movimento, entrada, legenda, botões, arrastar, cadeado, tamanho, sombra, menu curto do botão direito, ícone perto do relógio, leitura do volume.
- **Falta passar do C#:** a telinha do Menu (cores e opções), o guia da primeira vez, abrir junto com o Windows, verificar atualizações, a voz do Windows para frases personalizadas, o ícone e a versão dentro do `.exe`.
- **Linux:** a parte comum compila para Linux, mas a parte do sistema ainda não foi feita nem testada. Ajuda é bem-vinda: comece por `src/plataforma/linux/mod.rs`.

## Regras que não mudam
1. Só ler o **volume** que o sistema já mede. Nunca capturar, gravar, transcrever ou enviar áudio.
2. Nada de IA e nada de internet, a não ser quando a pessoa pedir para verificar atualizações.
3. Nunca tirar o foco do programa em uso, nem segurar cliques onde não há desenho.
4. `src/nucleo/` não chama Windows nem Linux. O que depende do sistema passa por `nucleo::sistema::Sistema`.
5. `ajustes.txt` continua igual ao do C#: `x;y;tamanho;trancada;com_voz;voz_natural;cor`. Cor nova entra no **fim** de `cor::TODAS`.

## Mapa
| Arquivo | O que tem |
|---|---|
| `src/main.rs` | opções da linha de comando |
| `src/nucleo/app.rs` | o cérebro: quando aparece, tamanho, mouse, botões, um quadro da animação (`App::quadro`) |
| `src/nucleo/app/testes.rs` | usa a `App` inteira num sistema de mentira |
| `src/nucleo/bola.rs` | desenho da bolinha (`Bola`) e da `Sombra` |
| `src/nucleo/cor.rs` | as dez cores |
| `src/nucleo/suave.rs` | volume vira movimento macio; fala simulada |
| `src/nucleo/abertura.rs` | a entrada pela tela |
| `src/nucleo/voz.rs` | a gravação da apresentação e o volume dela |
| `src/nucleo/botoes.rs`, `texto.rs`, `imagem.rs` | desenhos dos botões, letras, formas |
| `src/nucleo/ajustes.rs` | ler e escrever `ajustes.txt` e a frase de `apresentacao.txt` |
| `src/nucleo/som.rs` | os números que a leitura do som conta para a `App` |
| `src/nucleo/sistema.rs` | **a lista do que cada sistema precisa fazer** |
| `src/plataforma/windows/` | `mod.rs` (laço, cliques), `camada.rs` (janela transparente), `menu.rs`, `bandeja.rs` (ícone), `som.rs` (volume do Claude) |
| `src/plataforma/linux/mod.rs` | o que falta para o Linux |
| `recursos/liquido.rgb` | amostra de 160x160 cores, tirada da imagem original pela versão em C# |

## Onde mexer
| Para mudar | Vá em |
|---|---|
| Uma cor | `cor::TODAS` |
| Quanto cresce com a voz | `0.30 * nivel` em `Bola::desenhar`, e `FOLGA`/`CRESCE` em `app.rs` |
| Rapidez da reação | `Suave::passo` |
| Caminho e tempo da entrada | `abertura.rs` |
| Tamanho e lugar padrão | `ajustes::TAMANHO_PADRAO`, `ALTURA_PADRAO` em `app.rs` |
| Opções do botão direito | `Acao` e `App::menu` em `app.rs`; `abrir_menu` na parte do sistema |
| Reconhecer o app do Claude | `eh_app_do_claude` em `windows/som.rs` |

## Cuidados (erros que já aconteceram)
- Janela visível e ainda vazia segura cliques no canto da tela. As janelas nascem escondidas e só aparecem já desenhadas.
- O Windows chama `janela()` de dentro das nossas próprias chamadas. Por isso a Nix é usada com `com(...)`, que desiste se ela já estiver em uso. Nunca abrir menu dentro de `com`.
- No Windows 11 26300 o menu abre em branco; `menu::redesenhar` resolve.
- A imagem é `0xAARRGGBB` com a transparência já aplicada. O tiny-skia usa a ordem contrária, então `imagem::tinta` troca vermelho e azul.
- Conversa por voz = microfone **e** alto-falante do app abertos. Só é chamada nova se o alto-falante chegou a fechar.
- A dependência `windows` fica na 0.58: as mais novas pedem o `dlltool`, que não fica à mão na versão GNU do Rust.

## Compilar e testar
```
rustup default stable-x86_64-pc-windows-gnu
cargo build --release
cargo test
cargo check --target x86_64-unknown-linux-gnu
```
- **Pasta com acento no caminho:** a versão GNU falha na etapa final. Aponte `CARGO_TARGET_DIR` para uma pasta sem acento.
- `nix --demo` mostra uma fala simulada. `--teste` convive com outra Nix aberta. `--registro <arquivo>` anota volume e movimento.
- `cargo test ouvir_de_verdade -- --ignored --nocapture`, durante uma conversa por voz, mostra o volume lido.
- `cargo test fotos -- --ignored` grava as telas para olhar (veja `app/testes.rs`).
- Mudou o desenho? `cargo test gravar_quadros -- --ignored` grava quadros para comparar com o C#. Em 29/12/2026 a diferença era zero nas dez cores.

## Branches
- `linux-dev`: saiu do ponto em que a parte comum ficou pronta. É onde a versão de Linux deve ser feita.
- `rust-dev`: o desenvolvimento da versão para Windows. O que mudar em `src/nucleo/` deve ir para as duas.

## Consumo medido
Lado a lado com o C# 1.5.2, com a fala simulada, num i5-10400F (29/12/2026): processador 3,7% de um núcleo contra 5,0%; memória reservada 2,4 MB contra 27,5 MB.
Medir por ciclos (`QueryProcessCycleTime`): o tempo de processador comum do Windows erra muito em programas que trabalham em pedacinhos, como este.
`cargo test --release custo -- --ignored --nocapture` mostra o custo de desenhar um quadro.

## Versões e nomes no GitHub
- Rust: `rust-v1.0.0`, `rust-v1.1.0`... C#: `csharp-v1.6.0` em diante. Cada uma tem a própria numeração.
- As marcas antigas do C# (`v1.0.0` a `v1.5.2`) ficam como estão, para os links não quebrarem.
- "Verificar atualizações" deve procurar a maior versão **com o próprio prefixo** na lista de versões, e não usar `releases/latest`: a mais recente do GitHub pode ser da outra linguagem.
- A Nix em C# até a 1.5.2 ainda usa `releases/latest` e só entende marcas como `v1.5.2`. Quando a do Rust for a mais recente, ela avisa que não conseguiu atualizar; nada estraga, basta baixar à mão uma vez.
