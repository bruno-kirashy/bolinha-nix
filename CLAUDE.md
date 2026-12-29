# Nix em C#: mapa do projeto

Esta branch (`csharp-dev`) é a da versão em C#. A principal do projeto é a versão em Rust, na `main`; as novidades entram lá primeiro.

Leia este arquivo antes de abrir o código. Ele diz onde está cada coisa, para você ir direto ao trecho certo e gastar menos tokens. O
`nix.cs` tem mais de 1.300 linhas: procure pelo nome da classe ou do método em vez de ler o arquivo inteiro.

Se o seu trabalho é **instalar** a Nix para alguém, e não mexer no código, siga o `README.md`.

## O que é

Programa para Windows: uma bolinha sempre por cima da tela, que aparece durante as conversas por voz no app do Claude e se mexe conforme ele
fala. É um executável só, em C# 5 com .NET Framework 4 e Windows Forms, compilado com o `csc.exe` que já vem no Windows. Sem pacotes, sem
arquivo de projeto e sem instalador. Nomes, comentários e textos são em português.

## O que não pode mudar

- **Som:** só lê o medidor de volume do app do Claude. Nunca gravar, transcrever nem enviar áudio, e nunca chamar uma IA.
- **Internet:** só quando a pessoa clica em "Verificar atualizações".
- **Foco:** a bolinha não pode tirar o foco do programa que a pessoa está usando, e janelas invisíveis não podem segurar cliques.
- **Abrir com o Windows** e **falar na apresentação** vêm desligados. Só a pessoa liga.
- **Leveza:** escondida, quase não trabalha. Meça antes e depois de mexer na animação (os valores estão no `README.md`).

## Arquivos

| Arquivo | O que tem |
|---|---|
| `nix.cs` | o programa: início, cores, desenho da bolinha, janela, animação, mouse, ajustes e leitura do volume |
| `guia.cs` | `Telinha` (base das telas escuras), `Opcao` (chave de ligar e desligar) e `Guia` (telas da primeira vez) |
| `menu.cs` | `Painel`, a telinha "Menu", e `Linha`, cada linha dela |
| `atualizar.cs` | `Atualizador`: procura, baixa, confere e troca o `Nix.exe` |
| `compilar_nix.cmd` | cria o `Nix.exe`; todo `.cs` novo precisa entrar nele |
| `nix.png` | imagem de onde saem as cores da bolinha; vai dentro do programa |
| `nix.ico` | ícone do arquivo `Nix.exe` |
| `voz.wav` | gravação da apresentação; vai dentro do programa e não é coberta pela licença MIT |
| `imagens/` | imagens do `README.md` |

Fora do Git, na mesma pasta do programa: `Nix.exe`, `ajustes.txt` (criado sozinho) e `apresentacao.txt` (opcional, troca a frase).

## Onde mexer

| Para mudar | Vá em |
|---|---|
| Opções de linha de comando, impedir duas abertas | `Programa.Main` (`nix.cs`) |
| Cores | `Cor.Todas` (`nix.cs`) |
| Desenho da bolinha, "líquido", luz lateral | `Bola` (`nix.cs`) |
| Quanto e quão rápido ela cresce com a voz | `Suave.Passo` e `Janela.Cresce` (`nix.cs`) |
| Sombra e gotinhas do rastro | `Sombra` e `Gotinha` (`nix.cs`) |
| Passeio de entrada e apresentação | `Abertura`, `Janela.Abrir`, `Janela.MoverRastro` e `Janela.DesenharLegenda` (`nix.cs`) |
| Voz da apresentação | `Voz` (`nix.cs`) |
| Quando aparece e quando some | `Janela.Visivel` e `Janela.Quadro` (`nix.cs`) |
| Lugar e tamanho padrão | `Janela.LugarPadrao`, `TamanhoPadrao` e `AlturaPadrao` (`nix.cs`) |
| Botões embaixo da bolinha | `Botao`, `Icones`, `Janela.Barra`, `Janela.LugarDoBotao` e `Janela.DesenharBotoes` (`nix.cs`) |
| Arrastar, clicar, rodinha | `Janela.VerMouse`, `Janela.OnMouseDown` e `Janela.OnMouseWheel` (`nix.cs`) |
| Botão direito | construtor de `Janela` (`nix.cs`) |
| Opções da telinha Menu | `Janela.AbrirPainel` (o que tem, em `nix.cs`) e `Painel` (como desenha, em `menu.cs`) |
| Textos e páginas do guia | construtor de `Guia` (`guia.cs`) |
| Aparência comum do guia e do Menu | `Telinha` (`guia.cs`) |
| Abrir junto com o Windows | `ComWindows` (`nix.cs`) |
| Ler e guardar ajustes | `Janela.Ler` e `Janela.Guardar` (`nix.cs`) |
| Saber se há conversa e ler o volume | `OuvinteDoClaude` (`nix.cs`) |
| Atualização | `Janela.VerificarAtualizacao` (`nix.cs`) e `Atualizador` (`atualizar.cs`) |

## Como funciona

1. `OuvinteDoClaude` roda numa linha de execução própria. Uma vez por segundo pergunta ao Windows (WASAPI) se o `claude.exe` está com o
   microfone **e** o alto-falante abertos: isso é uma conversa. Com a bolinha na tela, lê o volume a cada 15 ms e publica em `Pico`.
2. O relógio de `Janela` chama `Quadro`: cerca de 60 vezes por segundo falando, 30 parada e 2 ou 3 escondida.
3. `Quadro` decide se ela aparece (`Visivel`), passa o volume por `Suave`, desenha com `Bola.Desenhar` e envia a imagem ao Windows com
   `Camada.Publicar`.
4. `Camada` é a base das janelas transparentes: `Janela`, `Sombra` e `Gotinha`. O guia e o Menu são janelas comuns, vindas de `Telinha`.

`ajustes.txt` é uma linha com sete campos: `x;y;tamanho;trancada;comVoz;vozNatural;cor`. O último é a posição em `Cor.Todas`. Campo novo entra
no fim, e `Ler` precisa continuar aceitando os arquivos antigos.

## Cuidados que já custaram um erro

- **Cor nova sempre no fim de `Cor.Todas`:** a posição é o que fica guardado. No meio da lista, troca a cor de quem já usa.
- **Janela transparente sem desenho segura cliques:** o .NET mostra a janela antes do primeiro `Publicar`. Por isso `Quadro` a esconde quando
  ela começa sumida.
- **Mostrar de novo com `ShowWindow`:** só com `SetWindowPos`, o .NET acha que ela continua invisível, e o botão direito dá erro.
- **Menu em branco no Windows 11 (visto na versão 26300):** `MenuVisivel` manda redesenhar os menus. Não tire.
- **Voz na caixa de som:** o microfone ouve a apresentação, e o Claude acha que foi a pessoa. Por isso ela vem muda.
- **Atualização:** não troque o `Nix.exe` à mão com a Nix aberta; ao clicar em "Verificar atualizações", ela não consegue trocar o arquivo.
- **C# 5:** o compilador do Windows não aceita recursos mais novos, como `$"..."`, `?.`, `nameof` ou `out var`.

## Compilar e testar

Feche a Nix e rode `compilar_nix.cmd`. Não há testes automáticos: confira à mão.

- `Nix.exe --demo`: fala simulada, sem precisar de conversa. Pode ficar aberta junto com a Nix normal.
- `Nix.exe --escondida`: começa só no ícone, como ao ligar o computador. Clique em toda a tela, inclusive nos cantos.
- `Nix.exe --guia`: mostra o guia da primeira vez.
- `Nix.exe --registro arquivo.txt`: anota volume e estado, só em números.

Antes de publicar, confira também o botão direito na bolinha e no ícone, cada linha do Menu, a troca de cor e o começo e o fim de uma conversa.

## Publicar uma versão

1. Mude o número nas duas linhas `AssemblyVersion` e `AssemblyFileVersion` do `nix.cs` e compile.
2. Atualize o `README.md`, e este arquivo se algo mudou de lugar. Os commits são em inglês.
3. Crie a versão no GitHub a partir desta branch, com a marca `csharp-vX.Y.Z`, igual ao número do código, e o arquivo `Nix.exe` com esse
   nome exato. O "Verificar atualizações" depende dos dois.
   Não marque como a mais recente (`gh release create ... --latest=false`): esse lugar é da versão em Rust, e o README dela aponta para lá.
4. Teste a atualização a partir da versão anterior, numa cópia em outra pasta.
