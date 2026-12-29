//! O guia da primeira vez: uma telinha escura com a bolinha no meio mostrando cada função.
//! Passa para o lado com as setas, as bolinhas de baixo, a rodinha do mouse ou o teclado.
use super::bola::Bola;
use super::botoes;
use super::cor::TODAS;
use super::imagem::{Imagem, Ret};
use super::suave::{Suave, aproximar, fala_simulada};
use super::telinha::{APAGADO, Base, CLARO, Chave, Chaves, Estado, Lapis, Pedido, Tecla, entre};
use super::texto::{Lado, Letra};
use std::ops::Range;

pub const LARG: f32 = 720.0;
pub const ALT: f32 = 500.0;
const MEIO: f32 = LARG / 2.0;
const BOLA_Y: f32 = 150.0;
const RAIO: f32 = 60.0;
/// Acima daqui fica a bolinha, que se mexe sempre; abaixo, os textos, que só são desenhados de novo quando mudam.
const DIVISA: f32 = 285.0;
const PULAR: Ret = Ret {
    x: LARG - 84.0,
    y: 14.0,
    l: 68.0,
    a: 30.0,
};
const COMECAR: Ret = Ret {
    x: MEIO - 75.0,
    y: 396.0,
    l: 150.0,
    a: 42.0,
};

#[derive(Default)]
struct Pagina {
    titulo: String,
    texto: String,
    nota: &'static str,
    chaves: Vec<(Chave, String)>,
    cores: bool,
    cena: Quadrinho,
}

/// O que a bolinha mostra em cada página.
#[derive(Default, Clone, Copy, PartialEq)]
enum Quadrinho {
    #[default]
    Falando,
    ApareceESome,
    Botoes,
    Passeio,
    Cadeado,
    Apresentacao,
    Quieta,
}

#[derive(Clone, Copy)]
struct Cena {
    x: f32,
    escala: f32,
    alfa: f32,
    pico: f32,
    barra: f32,
    tranca: f32,
    legenda: f32,
    aceso: Option<usize>,
}

impl Cena {
    fn misturar(a: Self, b: Self, k: f32) -> Self {
        let m = |a: f32, b: f32| a + (b - a) * k;
        Self {
            x: m(a.x, b.x),
            escala: m(a.escala, b.escala),
            alfa: m(a.alfa, b.alfa),
            pico: m(a.pico, b.pico),
            barra: m(a.barra, b.barra),
            tranca: if a.barra < 0.01 {
                b.tranca
            } else if b.barra < 0.01 {
                a.tranca
            } else {
                m(a.tranca, b.tranca)
            },
            legenda: m(a.legenda, b.legenda),
            aceso: if k < 0.5 { a.aceso } else { b.aceso },
        }
    }
}

struct Letras {
    titulo: Option<Letra>,
    texto: Option<Letra>,
    menor: Option<Letra>,
    legenda: Option<Letra>,
    nota: Option<Letra>,
}

/// O que muda a parte de baixo.
#[derive(PartialEq, Clone)]
struct Visto {
    posicao: f32,
    ponto: Option<usize>,
    cor_sobre: Option<usize>,
    comecar: bool,
    cor: usize,
    chaves: [Option<f32>; 3],
}

pub struct Guia {
    paginas: Vec<Pagina>,
    frase: String,
    bola: Bola,
    folha: Imagem,
    suave: Suave,
    chaves: Chaves,
    letras: Option<Letras>,
    posicao: f32,
    atual: usize,
    trocou_em: f64,
    antes: Option<Visto>,
}

fn macio(k: f64) -> f32 {
    let k = k.clamp(0.0, 1.0);
    (k * k * (3.0 - 2.0 * k)) as f32
}
fn seta(lado: f32) -> Ret {
    Ret::novo(if lado < 0.0 { 24.0 } else { LARG - 24.0 - 44.0 }, BOLA_Y - 22.0, 44.0, 44.0)
}
/// As chaves de uma página ficam lado a lado.
fn lugar_da_chave(i: usize, quantas: usize) -> Ret {
    let l = if quantas == 1 { 320.0 } else { 250.0 };
    let desvio = if quantas > 1 { 24.0 } else { 0.0 };
    Ret::novo(MEIO + (i as f32 - quantas as f32 / 2.0) * l + desvio, 389.0, l, 40.0)
}
/// Bolinhas de cor, lado a lado, com o nome embaixo.
fn amostra(i: usize) -> Ret {
    Ret::novo(MEIO + (i as f32 - (TODAS.len() - 1) as f32 / 2.0) * 68.0 - 32.0, 378.0, 64.0, 60.0)
}

impl Guia {
    pub fn novo(frase: &str, natural: bool, sistema: &str) -> Self {
        let p = |titulo: &str, texto: &str, cena: Quadrinho| Pagina {
            titulo: titulo.into(),
            texto: texto.into(),
            cena,
            ..Default::default()
        };
        let mut vozes = vec![(Chave::Falar, "Falar na apresentação".to_string())];
        if natural {
            vozes.push((Chave::VozNatural, "Voz natural".into()));
        }
        let junto = format!("Abrir junto com o {sistema}");
        let paginas = vec![
            p(
                frase,
                "Eu apareço quando você conversa por voz com o Claude no computador e me mexo conforme ele fala.",
                Quadrinho::Falando,
            ),
            p(
                "Só nas conversas",
                "Apareço quando a chamada começa e sumo quando ela termina. No resto do tempo, espero no ícone perto do relógio.",
                Quadrinho::ApareceESome,
            ),
            p(
                "Passe o mouse em mim",
                "Aparecem os botões: cadeado, diminuir, aumentar, mudar de lugar e minimizar. Com o botão direito, você abre o Menu.",
                Quadrinho::Botoes,
            ),
            p(
                "Do seu tamanho, no seu lugar",
                "Me arraste para onde quiser e use a rodinha do mouse para mudar o tamanho. Eu guardo a sua escolha.",
                Quadrinho::Passeio,
            ),
            Pagina {
                cores: true,
                ..p("Da cor que você quiser", "Escolha uma cor. Para trocar depois, abra o Menu.", Quadrinho::Falando)
            },
            p(
                "Trave com o cadeado",
                "Assim eu não saio do lugar nem mudo de tamanho sem querer. Continuo reagindo à voz do mesmo jeito.",
                Quadrinho::Cadeado,
            ),
            Pagina {
                chaves: vozes,
                nota: "A voz pode dar retorno na caixa de som: o microfone ouve, e o Claude acha que é você. Com fone, não.",
                ..p(
                    "Com voz ou sem voz",
                    "Eu me apresento no começo de cada chamada, só com o texto. Se quiser me ouvir, ligue a voz. Dá para mudar no Menu.",
                    Quadrinho::Apresentacao,
                )
            },
            Pagina {
                chaves: vec![(Chave::ComSistema, junto)],
                ..p(
                    "Sempre por perto",
                    &format!("Ligue para eu abrir junto com o {sistema}, sem aparecer na tela. Sem isso, me abra depois de ligar o computador."),
                    Quadrinho::Quieta,
                )
            },
            p(
                "Seu áudio fica com você",
                "Não gravo, não envio áudio e não gasto tokens: só leio o volume do app do Claude. Para rever este guia, abra o Menu.",
                Quadrinho::Falando,
            ),
        ];
        Self {
            paginas,
            frase: frase.into(),
            bola: Bola::default(),
            folha: Imagem::default(),
            suave: Suave::default(),
            chaves: Chaves::default(),
            letras: None,
            posicao: 0.0,
            atual: 0,
            trocou_em: 0.0,
            antes: None,
        }
    }

    // ---- lugares

    fn ultima(&self) -> bool {
        self.atual + 1 == self.paginas.len()
    }
    fn ponto(&self, i: usize) -> Ret {
        Ret::novo(MEIO + (i as f32 - (self.paginas.len() - 1) as f32 / 2.0) * 20.0 - 10.0, 454.0, 20.0, 20.0)
    }
    fn ponto_em(&self, b: &Base) -> Option<usize> {
        (0..self.paginas.len()).find(|i| b.sobre(self.ponto(*i)))
    }
    fn cor_em(&self, b: &Base) -> Option<usize> {
        (0..TODAS.len()).find(|i| self.paginas[self.atual].cores && b.sobre(amostra(*i)))
    }
    fn chave_em(&self, b: &Base) -> Option<Chave> {
        let c = &self.paginas[self.atual].chaves;
        (0..c.len()).find(|i| b.sobre(lugar_da_chave(*i, c.len()))).map(|i| c[i].0)
    }

    // ---- animação

    fn cena(&self, p: usize, t: f64, e: &Estado) -> Cena {
        let fala = fala_simulada(t);
        let mut c = Cena {
            x: 0.0,
            escala: 1.0,
            alfa: 1.0,
            pico: 0.0,
            barra: 0.0,
            tranca: 0.0,
            legenda: 0.0,
            aceso: None,
        };
        match self.paginas[p].cena {
            Quadrinho::Falando => c.pico = fala,
            Quadrinho::ApareceESome => {
                let v = t % 5.0;
                let s = macio(v / 0.5) * (1.0 - macio((v - 3.6) / 0.5));
                (c.alfa, c.escala) = (s, 0.7 + 0.3 * s);
                c.pico = if v > 0.6 && v < 3.4 { fala_simulada(v) } else { 0.0 };
            }
            Quadrinho::Botoes => (c.barra, c.aceso) = (1.0, Some((t / 0.9) as usize % 5)),
            Quadrinho::Passeio => (c.x, c.escala) = (120.0 * (t * 1.1).sin() as f32, 1.0 + 0.3 * (t * 0.75).sin() as f32),
            Quadrinho::Cadeado => {
                let u = t % 4.6;
                (c.barra, c.pico) = (1.0, fala * 0.8);
                c.tranca = macio((u - 1.2) / 0.4) * (1.0 - macio((u - 4.1) / 0.4));
                c.aceso = (u > 0.8 && u < 1.3).then_some(0);
            }
            Quadrinho::Apresentacao => (c.legenda, c.pico) = (1.0, if e.ajustes.com_voz { fala } else { 0.0 }),
            Quadrinho::Quieta => c.escala = 0.9,
        }
        c
    }

    fn ir(&mut self, p: usize, agora: f64) {
        if p < self.paginas.len() && p != self.atual {
            self.atual = p;
            self.trocou_em = agora;
        }
    }

    pub fn quadro(&mut self, b: &mut Base, agora: f64, dt: f32, e: &Estado) -> (Range<usize>, u32) {
        if self.letras.is_none() {
            self.trocou_em = agora;
            self.letras = Some(Letras {
                titulo: b.media(25.0),
                texto: b.normal(15.5),
                menor: b.normal(14.0),
                legenda: b.media(14.5),
                nota: b.normal(12.0),
            });
        }
        let alvo = self.atual as f32;
        aproximar(&mut self.posicao, alvo, dt, 0.11);
        if (alvo - self.posicao).abs() < 0.002 {
            self.posicao = alvo;
        }
        self.chaves.andar(e, dt);
        let (t, p) = (agora - self.trocou_em, self.posicao as usize);
        let depois = (p + 1).min(self.paginas.len() - 1);
        let cena = Cena::misturar(self.cena(p, t, e), self.cena(depois, t, e), self.posicao - p as f32);
        self.suave.passo(cena.pico, dt);
        self.em_cima(b, &cena, dt, e);

        let visto = Visto {
            posicao: self.posicao,
            ponto: self.ponto_em(b),
            cor_sobre: self.cor_em(b),
            comecar: self.ultima() && b.sobre(COMECAR),
            cor: e.ajustes.cor,
            chaves: self.chaves.todas(),
        };
        let divisa = b.linhas(0.0, DIVISA).end;
        if self.antes.as_ref() == Some(&visto) {
            return (0..divisa, 15);
        }
        self.embaixo(b, &visto, e);
        self.antes = Some(visto);
        (0..b.img.alt, 15)
    }

    // ---- desenho

    fn em_cima(&mut self, b: &mut Base, c: &Cena, dt: f32, e: &Estado) {
        let l = self.letras.as_ref().unwrap();
        let n = 2 * (RAIO * b.dpi * 1.75).ceil() as usize;
        self.folha.redimensionar(n, n);
        self.bola
            .desenhar(&mut self.folha, 0, n, RAIO * b.dpi * c.escala.min(1.3), self.suave.nivel * 0.8, dt, e.ajustes.cor);
        let (larg, linhas) = (b.img.larg, b.linhas(0.0, DIVISA));
        b.lapis().apagar(linhas, 0..larg);
        let canto = |centro: f32| (centro * b.dpi - n as f32 / 2.0) as i32;
        let (x, y) = (canto(MEIO + c.x), canto(BOLA_Y));
        b.img.por_cima(&self.folha, x, y, c.alfa.clamp(0.0, 1.0));

        for (lado, tem) in [(-1.0, self.atual > 0), (1.0, !self.ultima())] {
            if tem {
                let sobre = b.sobre(seta(lado));
                desenhar_seta(&mut b.lapis(), lado, sobre);
            }
        }
        if !self.ultima() {
            let cor = if b.sobre(PULAR) { CLARO } else { [132, 132, 140] };
            b.lapis().texto(&l.menor, "Pular", PULAR.x + PULAR.l / 2.0, PULAR.y + PULAR.a / 2.0, Lado::Meio, cor, 1.0);
        }
        if c.barra > 0.01 {
            desenhar_barra(&mut b.lapis(), c, e);
        }
        if c.legenda > 0.01 {
            let larg = l.legenda.as_ref().map_or(0.0, |l| l.largura(&self.frase)) / b.dpi + 30.0;
            let r = Ret::novo(MEIO - larg / 2.0, BOLA_Y + 86.0, larg, 30.0);
            let mut p = b.lapis();
            p.ret(r, 15.0, [44, 44, 48], c.legenda);
            p.texto(&l.legenda, &self.frase, MEIO, r.y + 15.0, Lado::Meio, CLARO, c.legenda);
        }
    }

    fn embaixo(&mut self, b: &mut Base, v: &Visto, e: &Estado) {
        let l = self.letras.as_ref().unwrap();
        let (larg, alt, divisa) = (b.img.larg, b.img.alt, b.linhas(0.0, DIVISA).end);
        let mut p = b.lapis();
        p.apagar(divisa..alt, 0..larg);
        // Cada página entra pelo lado e some no caminho.
        for (i, pag) in self.paginas.iter().enumerate() {
            let longe = i as f32 - v.posicao;
            let a = 1.0 - (longe.abs() * 1.6).min(1.0);
            if a <= 0.01 {
                continue;
            }
            let desvio = longe * 260.0;
            let x = MEIO + desvio;
            p.texto(&l.titulo, &pag.titulo, x, 309.0, Lado::Meio, CLARO, a);
            p.paragrafo(&l.texto, &pag.texto, x, 335.0, 482.0, APAGADO, a);
            for (k, (chave, nome)) in pag.chaves.iter().enumerate() {
                let r = lugar_da_chave(k, pag.chaves.len());
                let w = l.menor.as_ref().map_or(0.0, |l| l.largura(nome)) / p.dpi + 4.0;
                let x0 = r.x + r.l / 2.0 + desvio - (w + 54.0) / 2.0;
                p.texto(&l.menor, nome, x0, r.y + 20.0, Lado::Esquerda, CLARO, a);
                p.interruptor(x0 + w + 12.0, r.y + 8.0, self.chaves.em(*chave), a, e.cor());
            }
            if pag.cores {
                for (k, c) in TODAS.iter().enumerate() {
                    let (r, sobre, escolhida) = (amostra(k), v.cor_sobre == Some(k), k == v.cor);
                    let cx = r.x + r.l / 2.0 + desvio;
                    p.cor(c, cx, r.y + 20.0, if sobre { 15.5 } else { 14.0 }, a, escolhida);
                    p.texto(&l.nota, c.nome, cx, r.y + 51.0, Lado::Meio, if escolhida || sobre { CLARO } else { APAGADO }, a);
                }
            }
            p.texto(&l.nota, pag.nota, x, 440.0, Lado::Meio, [142, 142, 150], a);
            if i + 1 == self.paginas.len() {
                let cor = if v.comecar { entre(e.cor().destaque, [255, 255, 255], 0.16) } else { e.cor().destaque };
                p.ret(Ret { x: COMECAR.x + desvio, ..COMECAR }, COMECAR.a / 2.0, cor, a);
                p.texto(&l.legenda, "Começar", x, COMECAR.y + COMECAR.a / 2.0, Lado::Meio, e.cor().letra(), a);
            }
        }
        for i in 0..self.paginas.len() {
            let r = self.ponto(i);
            let perto = 1.0 - (i as f32 - v.posicao).abs().min(1.0);
            let apagada = if v.ponto == Some(i) { [130, 130, 138] } else { [78, 78, 84] };
            p.disco(r.x + 10.0, r.y + 10.0, 3.5 + 1.5 * perto, entre(apagada, e.cor().destaque, perto), 1.0);
        }
    }

    // ---- mouse e teclado

    pub fn clicavel(&self, b: &Base) -> bool {
        (self.atual > 0 && b.sobre(seta(-1.0)))
            || (!self.ultima() && (b.sobre(seta(1.0)) || b.sobre(PULAR)))
            || (self.ultima() && b.sobre(COMECAR))
            || self.chave_em(b).is_some()
            || self.cor_em(b).is_some()
            || self.ponto_em(b).is_some()
    }

    pub fn apertar(&mut self, b: &Base, agora: f64) -> Option<Pedido> {
        if self.atual > 0 && b.sobre(seta(-1.0)) {
            self.ir(self.atual - 1, agora);
        } else if !self.ultima() && b.sobre(seta(1.0)) {
            self.ir(self.atual + 1, agora);
        } else if b.sobre(if self.ultima() { COMECAR } else { PULAR }) {
            return Some(Pedido::Fechar);
        } else if let Some(c) = self.chave_em(b) {
            return Some(Pedido::Trocar(c));
        } else if let Some(c) = self.cor_em(b) {
            return Some(Pedido::Cor(c));
        } else if let Some(i) = self.ponto_em(b) {
            self.ir(i, agora);
        }
        None
    }

    pub fn roda(&mut self, para_cima: bool, agora: f64) {
        if agora - self.trocou_em > 0.25 {
            self.ir(if para_cima { self.atual.wrapping_sub(1) } else { self.atual + 1 }, agora);
        }
    }

    pub fn tecla(&mut self, t: Tecla, agora: f64, e: &Estado) -> Option<Pedido> {
        match t {
            Tecla::Sai => return Some(Pedido::Fechar),
            Tecla::Entra if self.ultima() => return Some(Pedido::Fechar),
            Tecla::Direita | Tecla::Entra => self.ir(self.atual + 1, agora),
            Tecla::Esquerda => self.ir(self.atual.wrapping_sub(1), agora),
            Tecla::Espaco => {
                let p = &self.paginas[self.atual];
                if p.cores {
                    return Some(Pedido::Cor((e.ajustes.cor + 1) % TODAS.len()));
                }
                return p.chaves.first().map(|c| Pedido::Trocar(c.0));
            }
            Tecla::Cima | Tecla::Baixo => {}
        }
        None
    }
}

fn desenhar_seta(p: &mut Lapis, lado: f32, sobre: bool) {
    let r = seta(lado);
    let (cx, y) = (r.x + r.l / 2.0, r.y + r.a / 2.0);
    p.disco(cx, y, r.l / 2.0, if sobre { [56, 56, 61] } else { [36, 36, 40] }, 1.0);
    let x = cx + lado * 2.5;
    p.linha(&[(x - lado * 5.5, y - 7.0), (x + lado * 1.5, y), (x - lado * 5.5, y + 7.0)], CLARO, 1.0, 2.0);
}

/// Os mesmos botões que aparecem embaixo da bolinha de verdade.
fn desenhar_barra(p: &mut Lapis, c: &Cena, e: &Estado) {
    const L: f32 = 32.0;
    let (larg, inteira) = ((5.0 - 4.0 * c.tranca) * L + 8.0, 5.0 * L + 8.0);
    let r = Ret::novo(MEIO - larg / 2.0, BOLA_Y + 84.0, larg, L + 4.0);
    p.ret(r, r.a / 2.0, [44, 44, 48], c.barra);
    for (i, botao) in botoes::TODOS.into_iter().enumerate() {
        let a = c.barra * if i == 0 { 1.0 } else { (1.0 - c.tranca * 2.5).max(0.0) };
        if a <= 0.0 {
            continue;
        }
        let x = if i == 0 { r.x + 4.0 } else { MEIO - inteira / 2.0 + 4.0 + i as f32 * L } + L / 2.0;
        let y = r.y + 2.0 + L / 2.0;
        let aceso = c.aceso == Some(i);
        if aceso {
            p.disco(x, y, L / 2.0 - 1.0, e.cor().destaque, a);
        }
        let tinta = if aceso { e.cor().tinta() } else { [255, 255, 255] };
        botoes::desenhar(p.img, botao, c.tranca > 0.5, tinta, a, x * p.dpi, y * p.dpi, p.dpi);
    }
}
