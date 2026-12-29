# Nix, a bolinha que reage à voz do Claude

![Oi, eu sou a Nix: a bolinha que ganha vida quando o Claude fala com você](imagens/capa.png)

Uma bolinha que fica por cima da tela e ganha vida quando o Claude fala com você por voz, no app do Claude para
Windows. Ela cresce num zoom suave, as cores se mexem por dentro como o líquido de uma luminária e, no silêncio, ela só respira.

**Não gasta tokens.** O programa não usa IA. Ele só lê o medidor de volume que o Windows já mantém para o app do Claude: não grava,
não transcreve e não envia áudio. Só usa a internet quando você clica em "Verificar atualizações".

## Duas versões: qual escolher?

![Rust e C# lado a lado: a Rust reserva 3 MB de memória contra 28 MB, usa 3,9% de um núcleo contra 5,1% e abre em 50 ms contra 130 ms](imagens/comparativo.png)

As duas têm a mesma aparência e as mesmas funções. Só uma fica aberta de cada vez.

- **Quer mais desempenho e menos consumo de memória? Priorize a Rust.** É a principal, a que recebe as novidades primeiro.
  [Baixar a versão em Rust](../../releases/latest).
- **Prefere C#, para usar ou mexer no código?** Ela [continua disponível](../../tree/csharp-dev) e também é leve: no dia a dia, a diferença de
  processador quase não se nota. [Baixar a versão em C#](../../releases/tag/csharp-v1.6.0).

| | C# 1.6.0 | Rust 1.0.0 | Diferença da Rust |
|---|---|---|---|
| Memória reservada, falando | 28 MB | cerca de 3 MB | **quase 90% menos** |
| Memória reservada, com o Menu aberto | 32 MB | 7 a 10 MB | **cerca de 70% menos** |
| Maior uso de memória, falando | 52 MB | 17 MB | **68% menos** |
| Processador, falando | 5,1% | 3,9% | **25% menos** |
| Processador, falando com o Menu aberto | 8,5% | 5,8% | **31% menos** |
| Processador, minimizada | 0,5% | 0,4% | **25% menos** |
| Tempo para abrir | cerca de 130 ms | cerca de 50 ms | **quase 3 vezes mais rápida** |
| Tamanho do arquivo | 0,7 MB | 1,3 MB | a C# é menor |

<details>
<summary>Como foi medido</summary>

Valores aproximados, com fala simulada e a bolinha no tamanho padrão, num Intel Core i5-10400F (6 núcleos, 12 threads). O processador é a
porcentagem de um núcleo só: o Gerenciador de Tarefas mostra números menores, porque divide por todas as threads. Uma bolinha maior gasta mais.
Com o Menu aberto, a Rust pode ocupar por um tempo mais memória do que a C# (17 a 34 MB contra cerca de 10 MB), mesmo reservando menos.

</details>

**Atualizações:** cada uma só procura versões da própria família. Nas [versões](../../releases), a marca da Rust começa com `rust-v` e a da C#, com
`csharp-v` (até a 1.5.2, só `v`).

**Linux:** a parte comum da versão em Rust já está pronta, mas a Nix **ainda não funciona no Linux**. Quer ajudar?
[Veja como continuar o projeto](#continuar-o-projeto).

## Instalar

Precisa de Windows 10 ou 11 e do **app do Claude para computador**. No navegador não funciona.

1. Baixe o `Nix.exe` na página da [versão mais nova](../../releases/latest).
2. Crie uma pasta só para ele, por exemplo `Documentos\Nix`, e coloque o arquivo lá. Evite `Arquivos de Programas`: ali o Windows
   não deixa a Nix guardar o lugar e o tamanho dela.
3. Dê dois cliques. O arquivo não tem assinatura digital, então o Windows pode avisar que não conhece o programa. Se você confia
   nele, clique em "Mais informações" e depois em "Executar assim mesmo". Se preferir, crie o seu a partir do código (veja abaixo).
4. Na primeira vez, um guia rápido mostra o que ela faz. Depois do "Começar", ela passeia pela tela, se apresenta e vai para o alto,
   no centro. Depois só aparece durante as conversas por voz. Se você mudar o
   lugar ou o tamanho, ela guarda o seu.

**Abrir junto com o Windows (recomendado):** clique com o botão direito na bolinha ou no ícone perto do relógio, abra o
"Menu" e ligue "Abrir junto com o Windows". Ela inicia escondida no ícone, sem passear pela tela nem falar, e aparece quando você começa uma conversa por voz. Sem
isso, você precisa abrir o `Nix.exe` depois de ligar o computador. Se mudar o arquivo de pasta, desligue e ligue a opção de novo.

**Desinstalar:** no Menu, desligue "Abrir junto com o Windows". Depois, no botão direito, escolha "Fechar a Nix" e apague a pasta.

**Atualizar:** botão direito, "Menu", "Verificar atualizações". Se houver versão nova, o aviso aparece ali mesmo.
Clique de novo, e ela baixa, confere se o arquivo chegou inteiro e abre a nova sozinha, com as suas escolhas guardadas.

**Vindo da versão em C#:** feche a Nix, troque o `Nix.exe` pelo novo na mesma pasta e abra. As escolhas continuam. Se você mudar de pasta,
ligue de novo "Abrir junto com o Windows".

## Usar

![Duas telas do guia da primeira vez](imagens/guia.png)

Passe o mouse por cima da bolinha para ver os botões:

| Botão | O que faz |
|---|---|
| Cadeado | Tranca: ela não sai do lugar nem muda de tamanho sem querer. Continua reagindo à voz. |
| − e + | Diminui e aumenta. A rodinha do mouse em cima dela também. |
| Setas | Muda de lugar. Arrastar a própria bolinha também. |
| Seta para baixo | Minimiza: vira um ícone perto do relógio e volta com um clique, ou sozinha na próxima conversa. |

O botão direito, na bolinha ou no ícone, mostra quatro opções: Minimizar, Trancar, Menu e Fechar a Nix. "Fechar a Nix" desliga o programa de vez, e aí ela não percebe mais
as conversas até ser aberta de novo; no dia a dia, prefira minimizar. Dois cliques no `Nix.exe` com ela já aberta fazem a bolinha
aparecer e se apresentar de novo. Um clique durante a entrada pula a apresentação.

### O Menu

![O Menu da Nix, com a cor Dark Orange e com a cor Dark Red](imagens/menu.png)

- **Cor:** passe o mouse numa cor para ver como fica e clique para escolher. Vale para a bolinha, a entrada, o guia, os
  botões e o ícone perto do relógio. Só o ícone do arquivo `Nix.exe` continua laranja.
- **Falar na apresentação:** vem desligado, e aí aparece só o texto. A voz pode dar retorno na caixa de som: o microfone ouve a
  apresentação e o Claude acha que foi você quem falou. Com fone de ouvido, isso não deve acontecer.
- **Voz natural:** fala com a gravação que vem no programa. Desligada, fala a voz em português do Windows.
- **Voltar ao lugar e tamanho padrão:** no alto da tela, no centro.
- **Como usar a Nix:** abre de novo o guia da primeira vez.
- **Verificar atualizações:** procura uma versão nova nesta página do GitHub.

![As dez cores: laranja, verde, azul, vermelho, roxo, rosa, branco, Dark, Dark Orange e Dark Red](imagens/cores.png)

## Trocar o nome

Na mesma pasta do `Nix.exe`, crie um arquivo `apresentacao.txt` (salvo em UTF-8):

```
Oi, eu sou a Nix
Oi! Eu sou a Nics.
```

A primeira linha é o texto que aparece na tela. A segunda é opcional: a mesma frase escrita do jeito que se fala, para a voz
pronunciar certo. A voz natural é uma gravação que só diz "Oi, eu sou a Nix"; com outra frase, fala a voz em português do próprio
Windows. Sem ela, aparece só o texto.

## Instalar com a ajuda do Claude

Mande para o Claude, no app do computador (aba Code), o link deste repositório e peça: "instale a bolinha para mim seguindo o README".

### Para o Claude que está ajudando na instalação

Estas são sugestões de passos. Vale sempre o que a pessoa pedir.

1. Pergunte com que nome ela quer chamar a assistente. Se ela não tiver escolhido nenhum, use "Claude".
2. Mostre de onde vem o arquivo, o tamanho e a pasta de destino, e só baixe o `Nix.exe` da página de versões depois do "sim" dela.
3. Crie o `apresentacao.txt` com esse nome. Com o nome Claude, por exemplo: `Oi, eu sou o Claude`.
4. Peça para a própria pessoa abrir o `Nix.exe` com dois cliques.
5. Pergunte se ela quer que você se apresente com esse nome nas conversas. Se quiser, guarde essa preferência onde ela preferir
   (a memória ou o `CLAUDE.md` dela), com um texto como: "Me chamo <nome> para esta pessoa. Quando ela perguntar meu nome, respondo
   <nome>. Se ela perguntar que IA eu sou ou qual é o meu nome verdadeiro, respondo que sou o Claude, da Anthropic."
6. Conte que existe a opção "Abrir junto com o Windows" no Menu (botão direito na bolinha) e deixe a própria pessoa ligar, se quiser.

## Como funciona

- **Conversa por voz:** a bolinha aparece quando o app do Claude está com o microfone e o alto-falante abertos ao mesmo tempo, e some
  uns 3 segundos depois que um deles fecha.
- **Só o som do Claude:** cada programa tem o próprio medidor de volume no Windows. Música, vídeos e jogos em outros programas não
  mexem com ela. Exceção: um vídeo tocado no navegador que fica dentro do app do Claude, durante uma conversa, deve mexer.
- **Apresentação:** acontece quando você abre o programa e em cada chamada nova. Não acontece quando ela abre junto com o Windows nem
  quando você só desliga e liga o microfone.

### Quanto ela consome

Veja a comparação em [Duas versões: qual escolher?](#duas-versões-qual-escolher)

## Criar o programa a partir do código

Vai mexer no código, sozinho ou com uma IA? Comece pelo [CLAUDE.md](CLAUDE.md): ele diz onde está cada coisa.

Com o [Rust](https://rust-lang.org) instalado, rode `cargo build --release`. O programa sai em `target/release/nix.exe`.
`Nix.exe --demo` mostra uma fala simulada, para ver o movimento sem estar numa conversa.

## Continuar o projeto

**Procura-se quem leve a Nix para o Linux.** A versão em Rust já foi pensada para isso: o desenho, as cores, os movimentos, o Menu e o guia
são os mesmos para os dois sistemas e já compilam para Linux. Falta a parte que conversa com o sistema, como a janela transparente, o
volume do app do Claude e o ícone perto do relógio.

| Quero mexer em... | Comece pela branch |
|---|---|
| Linux, em Rust | [rust-linux-dev](../../tree/rust-linux-dev): a lista do que falta está em [src/plataforma/linux/mod.rs](../../blob/rust-linux-dev/src/plataforma/linux/mod.rs) |
| Windows, em Rust | [rust-windows-dev](../../tree/rust-windows-dev) |
| Windows, em C# | [csharp-dev](../../tree/csharp-dev) |

1. Faça uma cópia do projeto na sua conta (botão "Fork"), com todas as branches.
2. Trabalhe a partir da branch certa. O `CLAUDE.md` de cada uma diz onde está cada coisa, para você ou para a sua IA.
3. Envie um pull request para essa mesma branch, contando o que mudou e como testou.

Toda mudança passa pela aprovação de [bruno-kirashy](https://github.com/bruno-kirashy) antes de entrar aqui. Para uma ideia grande, abra antes uma
[issue](../../issues) para combinar.

## Licença

O código é aberto, com a [licença MIT](LICENSE): você pode usar, mudar e distribuir, mantendo o aviso com o crédito de
[bruno-kirashy](https://github.com/bruno-kirashy).

A licença não vale para a gravação `recursos/voz.wav`, que também vai dentro do `Nix.exe`: ela é a voz do app do Claude. Se for distribuir a sua
própria versão, troque a gravação por outra.

---

Projeto independente, sem ligação oficial com a Anthropic. Claude é uma marca da Anthropic.
