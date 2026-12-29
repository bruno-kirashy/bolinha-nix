//! A base das telinhas escuras: o guia e o Menu. Tudo é medido em pontos e escalado na hora de desenhar.
use super::ajustes::Ajustes;
use super::cor::{Cor, Rgb, TODAS};
use super::guia::Guia;
use super::imagem::{Imagem, Ret, arredondado};
use super::painel::Painel;
use super::sistema::{Peso, Sistema, Tela};
use super::suave::aproximar;
use super::texto::{Lado, Letra};
use std::ops::Range;
use tiny_skia::{PathBuilder, Transform};

pub const FUNDO: Rgb = [22, 22, 24];
pub const CLARO: Rgb = [245, 245, 247];
pub const APAGADO: Rgb = [174, 174, 182];

/// As opções de ligar e desligar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Chave {
    Falar,
    VozNatural,
    ComSistema,
}

/// O que a pessoa pediu com um clique ou uma tecla.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pedido {
    Cor(usize),
    Trocar(Chave),
    Padrao,
    ComoUsar,
    Atualizar,
    Fechar,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tecla {
    Direita,
    Esquerda,
    Cima,
    Baixo,
    Espaco,
    Entra,
    Sai,
}

/// O que as telinhas precisam saber para se desenhar.
pub struct Estado<'a> {
    pub ajustes: &'a Ajustes,
    pub com_sistema: bool,
    /// Acabou de voltar ao lugar e ao tamanho padrão.
    pub voltou: bool,
    /// O que está escrito na linha "Verificar atualizações".
    pub recado: &'a str,
}

impl Estado<'_> {
    pub fn ligada(&self, c: Chave) -> bool {
        match c {
            Chave::Falar => self.ajustes.com_voz,
            Chave::VozNatural => self.ajustes.voz_natural,
            Chave::ComSistema => self.com_sistema,
        }
    }
    pub fn cor(&self) -> &'static Cor {
        &TODAS[self.ajustes.cor]
    }
}

/// A posição de cada chave: 0 desligada, 1 ligada. Desliza em vez de pular.
#[derive(Default)]
pub struct Chaves([Option<f32>; 3]);

impl Chaves {
    /// Devolve se alguma ainda está deslizando.
    pub fn andar(&mut self, e: &Estado, dt: f32) -> bool {
        let mut andando = false;
        for c in [Chave::Falar, Chave::VozNatural, Chave::ComSistema] {
            let alvo = if e.ligada(c) { 1.0 } else { 0.0 };
            let p = self.0[c as usize].get_or_insert(alvo);
            aproximar(p, alvo, dt, 0.07);
            if (*p - alvo).abs() < 0.004 {
                *p = alvo;
            }
            andando |= *p != alvo;
        }
        andando
    }
    pub fn em(&self, c: Chave) -> f32 {
        self.0[c as usize].unwrap_or(0.0)
    }
    pub fn todas(&self) -> [Option<f32>; 3] {
        self.0
    }
}

/// O que é igual nas duas: janela, letras e mouse.
pub struct Base {
    pub img: Imagem,
    pub dpi: f32,
    /// Canto da janela na tela.
    pub x: i32,
    pub y: i32,
    /// Onde o mouse está, em pontos da telinha.
    pub mouse: (f32, f32),
    pega: Option<(i32, i32)>,
    normal: Option<Letra>,
    media: Option<Letra>,
}

pub const FORA: (f32, f32) = (-1.0, -1.0);

impl Base {
    /// No meio da área livre, e cabendo até em tela pequena.
    pub fn nova(larg: f32, alt: f32, area: Tela, escala: f32, s: &dyn Sistema) -> Self {
        let dpi = escala.max(0.5).min(area.l as f32 / larg).min(area.a as f32 / alt);
        let (l, a) = ((larg * dpi) as i32, (alt * dpi) as i32);
        let letra = |p| s.fonte(p).and_then(Letra::nova);
        Self {
            img: Imagem::nova(l.max(1) as usize, a.max(1) as usize),
            dpi,
            x: area.x + (area.l - l) / 2,
            y: area.y + (area.a - a) / 2,
            mouse: FORA,
            pega: None,
            normal: letra(Peso::Normal),
            media: letra(Peso::Medio),
        }
    }
    pub fn normal(&self, corpo: f32) -> Option<Letra> {
        self.normal.as_ref().map(|l| l.com_corpo(corpo * self.dpi))
    }
    pub fn media(&self, corpo: f32) -> Option<Letra> {
        self.media.as_ref().map(|l| l.com_corpo(corpo * self.dpi))
    }
    pub fn sobre(&self, r: Ret) -> bool {
        r.tem(self.mouse.0, self.mouse.1)
    }
    pub fn linhas(&self, de: f32, ate: f32) -> Range<usize> {
        ((de * self.dpi) as usize).min(self.img.alt)..((ate * self.dpi).ceil() as usize).min(self.img.alt)
    }
    pub fn lapis(&mut self) -> Lapis<'_> {
        Lapis {
            dpi: self.dpi,
            img: &mut self.img,
        }
    }
}

/// Desenha em pontos.
pub struct Lapis<'a> {
    pub img: &'a mut Imagem,
    pub dpi: f32,
}

pub fn entre(a: Rgb, b: Rgb, k: f32) -> Rgb {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k) as u8)
}

impl Lapis<'_> {
    fn escala(&self) -> Transform {
        Transform::from_scale(self.dpi, self.dpi)
    }
    pub fn apagar(&mut self, linhas: Range<usize>, colunas: Range<usize>) {
        const COR: u32 = 0xff00_0000 | (FUNDO[0] as u32) << 16 | (FUNDO[1] as u32) << 8 | FUNDO[2] as u32;
        for y in linhas {
            let l = self.img.larg;
            self.img.pontos[y * l..][colunas.clone()].fill(COR);
        }
    }
    pub fn ret(&mut self, r: Ret, raio: f32, cor: Rgb, alfa: f32) {
        if let Some(f) = arredondado(r, raio) {
            self.img.preencher_em(&f, cor, alfa, self.escala());
        }
    }
    pub fn contorno(&mut self, r: Ret, raio: f32, cor: Rgb, grossura: f32) {
        if let Some(f) = arredondado(r, raio) {
            self.img.riscar(&f, cor, 1.0, grossura, self.escala());
        }
    }
    pub fn linha(&mut self, pontos: &[(f32, f32)], cor: Rgb, alfa: f32, grossura: f32) {
        let mut p = PathBuilder::new();
        p.move_to(pontos[0].0, pontos[0].1);
        for q in &pontos[1..] {
            p.line_to(q.0, q.1);
        }
        if let Some(f) = p.finish() {
            self.img.riscar(&f, cor, alfa, grossura, self.escala());
        }
    }

    /// Pinta em volta de (cx, cy) até `raio` pontos. `cor` recebe a posição em relação ao centro, já em pontos da tela, e a
    /// distância; devolve a cor e quanto ela cobre.
    fn redondo(&mut self, cx: f32, cy: f32, raio: f32, cor: impl Fn(f32, f32, f32) -> (Rgb, f32)) {
        let (cx, cy, r) = (cx * self.dpi - 0.5, cy * self.dpi - 0.5, raio * self.dpi + 1.0);
        for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                let (c, cobre) = cor(dx, dy, dx.hypot(dy));
                if cobre > 0.0 {
                    self.img.misturar(x, y, c, cobre);
                }
            }
        }
    }
    pub fn disco(&mut self, cx: f32, cy: f32, raio: f32, cor: Rgb, alfa: f32) {
        let r = raio * self.dpi;
        self.redondo(cx, cy, raio, |_, _, d| (cor, (r - d + 0.5).clamp(0.0, 1.0) * alfa));
    }
    fn anel(&mut self, cx: f32, cy: f32, raio: f32, grossura: f32, cor: Rgb, alfa: impl Fn(f32, f32) -> f32) {
        let (r, g) = (raio * self.dpi, grossura * self.dpi / 2.0);
        self.redondo(cx, cy, raio + grossura, |dx, dy, d| (cor, (g - (d - r).abs() + 0.5).clamp(0.0, 1.0) * alfa(dx / r, dy / r)));
    }

    /// Uma bolinha para escolher a cor.
    pub fn cor(&mut self, c: &Cor, x: f32, y: f32, raio: f32, alfa: f32, escolhida: bool) {
        let r = raio * self.dpi;
        let (s, k) = 55f32.to_radians().sin_cos();
        self.redondo(x, y, raio, |dx, dy, d| {
            let t = (0.5 + (dx * k + dy * s) / (2.0 * r * (s + k))).clamp(0.0, 1.0);
            (entre(c.claro, c.escuro, t), (r - d + 0.5).clamp(0.0, 1.0) * alfa)
        });
        if let Some(fio) = c.fio {
            self.anel(x, y, raio, 1.0, fio, |_, _| alfa);
        }
        if let Some(vidro) = c.vidro {
            self.anel(x, y, raio - 1.2, 2.4, vidro, |dx, dy| {
                let t = 0.5 + (dx + dy) / 4.0;
                let luz = if t < 0.45 { t / 0.45 * 0.15 } else { 0.15 + (t - 0.45) / 0.35 * 0.85 };
                luz.min(1.0) * alfa
            });
        }
        if escolhida {
            self.anel(x, y, 19.0, 2.0, CLARO, |_, _| alfa);
        }
    }

    pub fn interruptor(&mut self, x: f32, y: f32, k: f32, alfa: f32, cor: &Cor) {
        self.ret(Ret::novo(x, y, 42.0, 24.0), 12.0, entre([72, 72, 78], cor.destaque, k), alfa);
        self.disco(x + 12.0 + 18.0 * k, y + 12.0, 9.0, entre([255, 255, 255], cor.tinta(), k), alfa);
    }

    /// `cy`: o meio da linha.
    pub fn texto(&mut self, l: &Option<Letra>, s: &str, x: f32, cy: f32, lado: Lado, cor: Rgb, alfa: f32) {
        if let Some(l) = l {
            l.escrever(self.img, s, x * self.dpi, cy * self.dpi, lado, cor, alfa);
        }
    }
    /// Quebra em linhas de até `larg` pontos, centralizadas em `cx`, a partir de `topo`.
    pub fn paragrafo(&mut self, l: &Option<Letra>, s: &str, cx: f32, topo: f32, larg: f32, cor: Rgb, alfa: f32) {
        let Some(l) = l else { return };
        let alt = l.altura();
        for (i, linha) in l.quebrar(s, larg * self.dpi).iter().enumerate() {
            l.escrever(self.img, linha, cx * self.dpi, topo * self.dpi + alt * (i as f32 + 0.5), Lado::Meio, cor, alfa);
        }
    }
}

pub enum Conteudo {
    Guia(Guia),
    Menu(Painel),
}

pub struct Telinha {
    pub base: Base,
    pub conteudo: Conteudo,
}

impl Telinha {
    /// Desenha um quadro. Devolve as linhas que mudaram e de quantos em quantos milésimos ela quer o próximo.
    pub fn quadro(&mut self, agora: f64, dt: f32, e: &Estado) -> (Range<usize>, u32) {
        match &mut self.conteudo {
            Conteudo::Guia(g) => g.quadro(&mut self.base, agora, dt, e),
            Conteudo::Menu(p) => p.quadro(&mut self.base, agora, dt, e),
        }
    }

    /// `x` e `y` em pontos da tela, a partir do canto da telinha. Devolve se ali dá para clicar.
    pub fn apontar(&mut self, x: i32, y: i32) -> bool {
        self.base.mouse = ((x as f32 + 0.5) / self.base.dpi, (y as f32 + 0.5) / self.base.dpi);
        match &self.conteudo {
            Conteudo::Guia(g) => g.clicavel(&self.base),
            Conteudo::Menu(p) => p.clicavel(&self.base),
        }
    }

    /// Arrastar pelo fundo muda a telinha de lugar. `m`: o mouse na tela.
    pub fn arrastar(&mut self, m: (i32, i32)) -> bool {
        if let Some(p) = self.base.pega {
            (self.base.x, self.base.y) = (m.0 - p.0, m.1 - p.1);
        }
        self.base.pega.is_some()
    }
    pub fn soltar(&mut self) {
        self.base.pega = None;
    }
    pub fn sair(&mut self) {
        self.base.mouse = FORA;
    }

    pub fn apertar(&mut self, m: (i32, i32), agora: f64) -> Option<Pedido> {
        let (r, clicou) = match &mut self.conteudo {
            Conteudo::Guia(g) => (g.apertar(&self.base, agora), g.clicavel(&self.base)),
            Conteudo::Menu(p) => (p.apertar(&self.base, agora), p.clicavel(&self.base)),
        };
        if r.is_none() && !clicou {
            self.base.pega = Some((m.0 - self.base.x, m.1 - self.base.y));
        }
        r
    }
    pub fn tecla(&mut self, t: Tecla, agora: f64, e: &Estado) -> Option<Pedido> {
        match &mut self.conteudo {
            Conteudo::Guia(g) => g.tecla(t, agora, e),
            Conteudo::Menu(p) => p.tecla(t, agora, e),
        }
    }
    pub fn roda(&mut self, para_cima: bool, agora: f64) {
        if let Conteudo::Guia(g) = &mut self.conteudo {
            g.roda(para_cima, agora);
        }
    }
}
