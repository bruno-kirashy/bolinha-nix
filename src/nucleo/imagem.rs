//! Uma imagem com transparência, no formato que Windows e Linux aceitam direto: `0xAARRGGBB`, com a transparência já aplicada.
use super::cor::Rgb;
use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, PixmapMut, Stroke, Transform};

#[derive(Default)]
pub struct Imagem {
    pub larg: usize,
    pub alt: usize,
    pub pontos: Vec<u32>,
}

impl Imagem {
    pub fn nova(larg: usize, alt: usize) -> Self {
        Self {
            larg,
            alt,
            pontos: vec![0; larg * alt],
        }
    }
    pub fn redimensionar(&mut self, larg: usize, alt: usize) {
        if larg != self.larg || alt != self.alt {
            *self = Self::nova(larg, alt);
        }
    }
    pub fn limpar(&mut self) {
        self.pontos.fill(0);
    }
    fn tela(&mut self) -> PixmapMut<'_> {
        // SAFETY: um `Vec<u32>` são bytes contíguos, e `u8` não pede alinhamento.
        let bytes = unsafe { std::slice::from_raw_parts_mut(self.pontos.as_mut_ptr().cast::<u8>(), self.pontos.len() * 4) };
        PixmapMut::from_bytes(bytes, self.larg as u32, self.alt as u32).expect("imagem vazia")
    }
    pub fn preencher(&mut self, forma: &Path, cor: Rgb, alfa: f32) {
        self.tela().fill_path(forma, &tinta(cor, alfa), FillRule::Winding, Transform::identity(), None);
    }
    /// Traço de pontas redondas. `t` leva o desenho do ícone (centrado em 0,0) para o lugar dele.
    pub fn riscar(&mut self, forma: &Path, cor: Rgb, alfa: f32, grossura: f32, t: Transform) {
        let s = Stroke {
            width: grossura,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        self.tela().stroke_path(forma, &tinta(cor, alfa), &s, t, None);
    }
    pub fn preencher_em(&mut self, forma: &Path, cor: Rgb, alfa: f32, t: Transform) {
        self.tela().fill_path(forma, &tinta(cor, alfa), FillRule::Winding, t, None);
    }
    /// Põe outra imagem por cima, com o canto dela em (x, y). O que passar da borda não aparece.
    pub fn por_cima(&mut self, outra: &Imagem, x: i32, y: i32, alfa: f32) {
        let forca = (alfa.clamp(0.0, 1.0) * 256.0) as u32;
        for (j, linha) in outra.pontos.chunks_exact(outra.larg.max(1)).enumerate() {
            let y = y + j as i32;
            if y < 0 || y as usize >= self.alt {
                continue;
            }
            let destino = &mut self.pontos[y as usize * self.larg..][..self.larg];
            for (i, p) in linha.iter().enumerate() {
                let x = x + i as i32;
                if *p == 0 || x < 0 || x as usize >= destino.len() {
                    continue;
                }
                let d = &mut destino[x as usize];
                let resto = 256 - (((p >> 24) * forca) >> 8) * 256 / 255;
                let canal = |s: u32| (((((p >> s) & 255) * forca + ((*d >> s) & 255) * resto) >> 8).min(255)) << s;
                *d = canal(24) | canal(16) | canal(8) | canal(0);
            }
        }
    }
    /// Mistura um ponto por cima do que já existe. `cobre`: 0 a 1.
    pub fn misturar(&mut self, x: i32, y: i32, cor: Rgb, cobre: f32) {
        if x < 0 || y < 0 || x as usize >= self.larg || y as usize >= self.alt {
            return;
        }
        let p = &mut self.pontos[y as usize * self.larg + x as usize];
        let a = cobre.clamp(0.0, 1.0);
        let canal = |desloca: u32, novo: f32| ((((*p >> desloca) & 255) as f32 * (1.0 - a) + novo * a + 0.5) as u32) << desloca;
        *p = canal(24, 255.0) | canal(16, cor[0] as f32) | canal(8, cor[1] as f32) | canal(0, cor[2] as f32);
    }
}

/// O tiny-skia guarda os canais como R, G, B, A; aqui eles são B, G, R, A. Trocar o vermelho pelo azul na tinta evita converter a imagem.
fn tinta(c: Rgb, alfa: f32) -> Paint<'static> {
    let mut p = Paint {
        anti_alias: true,
        ..Default::default()
    };
    let f = |v: u8| v as f32 / 255.0;
    p.set_color(Color::from_rgba(f(c[2]), f(c[1]), f(c[0]), alfa.clamp(0.0, 1.0)).unwrap());
    p
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Ret {
    pub x: f32,
    pub y: f32,
    pub l: f32,
    pub a: f32,
}

impl Ret {
    pub fn novo(x: f32, y: f32, l: f32, a: f32) -> Self {
        Self { x, y, l, a }
    }
    pub fn dir(&self) -> f32 {
        self.x + self.l
    }
    pub fn baixo(&self) -> f32 {
        self.y + self.a
    }
    pub fn tem(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.dir() && y >= self.y && y < self.baixo()
    }
}

pub fn arredondado(r: Ret, raio: f32) -> Option<Path> {
    const K: f32 = 0.552_284_8; // aproxima um quarto de círculo
    let q = raio.min(r.l / 2.0).min(r.a / 2.0);
    let c = q * (1.0 - K);
    let mut p = PathBuilder::new();
    p.move_to(r.x + q, r.y);
    p.line_to(r.dir() - q, r.y);
    p.cubic_to(r.dir() - c, r.y, r.dir(), r.y + c, r.dir(), r.y + q);
    p.line_to(r.dir(), r.baixo() - q);
    p.cubic_to(r.dir(), r.baixo() - c, r.dir() - c, r.baixo(), r.dir() - q, r.baixo());
    p.line_to(r.x + q, r.baixo());
    p.cubic_to(r.x + c, r.baixo(), r.x, r.baixo() - c, r.x, r.baixo() - q);
    p.line_to(r.x, r.y + q);
    p.cubic_to(r.x, r.y + c, r.x + c, r.y, r.x + q, r.y);
    p.close();
    p.finish()
}
