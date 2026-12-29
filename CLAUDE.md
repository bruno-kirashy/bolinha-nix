# Nix em Rust: guia para quem mexe no código (pessoa ou IA)

Bolinha que fica por cima de tudo e reage à voz do app do Claude. Leia este arquivo antes de abrir o código: ele diz onde está cada coisa.
Os nomes no código são em português. O comportamento veio da versão em C# (1.5.2).

## Situação
- **Windows:** tem tudo o que a versão em C# tem.
- **Linux:** a parte comum, com o Menu e o guia, compila para Linux, mas a parte do sistema ainda não foi feita nem testada. Ajuda é bem-vinda: comece por `src/plataforma/linux/mod.rs`.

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
| `src/nucleo/app/telinhas.rs` | a parte da `App` que cuida do Menu, do guia, da voz do sistema e da atualização |
| `src/nucleo/app/testes.rs` | usa a `App` inteira num sistema de mentira |
| `src/nucleo/telinha.rs` | base do Menu e do guia: cores, letras, chaves, mouse, `Pedido` (o que a pessoa escolheu) |
| `src/nucleo/painel.rs` | o Menu |
| `src/nucleo/guia.rs` | o guia da primeira vez: páginas, textos e cenas |
| `src/nucleo/atualizar.rs` | procura, baixa, confere e troca o programa |
| `src/nucleo/bola.rs` | desenho da bolinha (`Bola`) e da `Sombra` |
| `src/nucleo/cor.rs` | as dez cores |
| `src/nucleo/suave.rs` | volume vira movimento macio; fala simulada |
| `src/nucleo/abertura.rs` | a entrada pela tela |
| `src/nucleo/voz.rs` | a gravação da apresentação e o volume dela |
| `src/nucleo/botoes.rs`, `texto.rs`, `imagem.rs` | desenhos dos botões, letras, formas |
| `src/nucleo/ajustes.rs` | ler e escrever `ajustes.txt` e a frase de `apresentacao.txt` |
| `src/nucleo/som.rs` | os números que a leitura do som conta para a `App` |
| `src/nucleo/sistema.rs` | **a lista do que cada sistema precisa fazer** |
| `src/plataforma/windows/` | `mod.rs` (laço, cliques), `camada.rs` (janela transparente), `telinha.rs` (janela do Menu e do guia), `menu.rs` (botão direito), `bandeja.rs` (ícone), `som.rs` (volume do Claude), `fala.rs` (voz do Windows), `inicio.rs` (abrir junto), `internet.rs` |
| `build.rs` | põe o ícone e a versão dentro do `.exe`, sem programa a mais |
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
| Opções e textos do Menu | `Painel::novo`; o que cada uma faz, `App::atender` em `app/telinhas.rs` |
| Páginas do guia | `Guia::novo` |
| Recados da atualização | `Atualizacao::recado` em `app/telinhas.rs` |
| Número da versão | `version` em `Cargo.toml` (vai para o Menu e para o arquivo) |
| Opções do botão direito | `Acao` e `App::menu` em `app.rs`; `abrir_menu` na parte do sistema |
| Reconhecer o app do Claude | `eh_app_do_claude` em `windows/som.rs` |

## Cuidados (erros que já aconteceram)
- Janela visível e ainda vazia segura cliques no canto da tela. As janelas nascem escondidas e só aparecem já desenhadas.
- O Windows chama `janela()` de dentro das nossas próprias chamadas. Por isso a Nix é usada com `com(...)`, que desiste se ela já estiver em uso. Nunca abrir menu dentro de `com`.
- Trabalho demorado (voz do sistema, internet) roda fora da linha principal, com `a_parte`; a resposta é vista no quadro seguinte.
- O Windows toca o som direto da memória: ele precisa ficar guardado em `Win::tocando` até acabar.
- Não trocar o `Nix.exe` à mão com ele aberto e depois usar "Verificar atualizações". O programa aberto vira `Nix.exe.antigo` e some na próxima abertura.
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
- `nix --guia` mostra o guia da primeira vez. `--atualizada` espera a versão antiga fechar.
- Com `--demo` ou `--teste`, "Abrir junto com o Windows" usa o nome `NixTeste` no registro, para não mexer na de verdade.
- `cargo test -- --ignored voz_do_windows` e `internet_de_verdade` usam a voz e a internet deste computador, sem tocar som.
- `cargo test ouvir_de_verdade -- --ignored --nocapture`, durante uma conversa por voz, mostra o volume lido.
- `cargo test fotos -- --ignored` grava as telas para olhar (veja `app/testes.rs`).
- Mudou o desenho? `cargo test gravar_quadros -- --ignored` grava quadros para comparar com o C#. Em 29/12/2026 a diferença era zero nas dez cores.

## Publicar
O compilador grava no programa o caminho das pastas de quem compilou, com o nome de usuário. Para tirar, compile assim (no Bash do Git):
```
RUSTFLAGS="--remap-path-prefix=$(cygpath -w ~)=." cargo build --release
grep -a -c -i "$USERNAME" target/release/nix.exe     # tem que dar 0
```
O arquivo vai para a versão com o nome `Nix.exe`. Só publicar com o "sim" do dono do projeto.

## Branches
- `main`: a versão em Rust publicada. Recebe o que foi aprovado na `rust-windows-dev`.
- `csharp-dev`: a versão em C#, com o próprio `CLAUDE.md`.
- `rust-linux-dev`: saiu do ponto em que a parte comum ficou pronta. É onde a versão de Linux deve ser feita.
- `rust-windows-dev`: o desenvolvimento da versão para Windows. O que mudar em `src/nucleo/` nasce aqui e depois é levado para a outra só com os arquivos comuns, sem misturar o código do Windows:
  `git checkout rust-windows-dev -- src/nucleo src/main.rs build.rs recursos CLAUDE.md AGENTS.md Cargo.toml Cargo.lock`

## Consumo medido
Lado a lado com o C# 1.5.2, com a fala simulada, num i5-10400F (29/12/2026): processador 3,7% de um núcleo contra 5,0%; memória reservada 2,4 MB contra 27,5 MB.
Com o Menu aberto e a bolinha falando: 5,4% de um núcleo, 10 MB reservados e 34 MB em uso. Minimizada: 0,35% e 3 MB reservados.
Medir por ciclos (`QueryProcessCycleTime`): o tempo de processador comum do Windows erra muito em programas que trabalham em pedacinhos, como este.
`cargo test --release custo -- --ignored --nocapture` mostra o custo de desenhar um quadro.

## Versões e nomes no GitHub
- Rust: `rust-v1.0.0`, `rust-v1.1.0`... C#: `csharp-v1.6.0` em diante. Cada uma tem a própria numeração.
- As marcas antigas do C# (`v1.0.0` a `v1.5.2`) ficam como estão, para os links não quebrarem.
- "Verificar atualizações" só enxerga a própria família: a **marca** diz a linguagem (`rust-v`) e o **nome do arquivo** diz o sistema
  (`Nix.exe` no Windows; o Linux terá outro, em `Sistema::arquivo`). Nunca usar `releases/latest`: a mais recente pode ser da outra.
- O lugar de "mais recente" do GitHub é sempre da Rust, porque o README aponta para `releases/latest`. As de C# são publicadas com `--latest=false`.
- A Nix em C# até a 1.5.2 ainda usa `releases/latest` e só entende marcas como `v1.5.2`. Quando a do Rust for a mais recente, ela avisa que não conseguiu atualizar; nada estraga, basta baixar à mão uma vez.
