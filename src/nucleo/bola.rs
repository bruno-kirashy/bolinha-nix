//! O desenho da bolinha: círculo perfeito, com as cores girando por dentro como numa luminária de líquido.
use super::cor::{Cor, Rgb, TODAS};
use super::imagem::Imagem;
use std::f64::consts::TAU;

/// Lado da amostra de cores em `recursos/liquido.rgb`.
const T: usize = 160;
/// A amostra vai de -1,3 a +1,3 raios.
const ALCANCE: f32 = 1.3;
const GOTAS: usize = 4;
static ORIGINAL: &[u8; T * T * 3] = include_bytes!("../../recursos/liquido.rgb");
/// No laranja, quem muda do escuro ao claro é o canal verde.
const VERDE_ESCURO: f32 = 62.0;
const VERDE_CLARO: f32 = 180.0;

/// Vermelho, verde, azul e um espaço vazio: com quatro números, o processador faz as contas dos canais de uma vez.
type Pixel = [f32; 4];

/// As contas de uma linha do desenho, guardadas para o processador fazer vários pontos por vez.
#[derive(Default)]
struct Linha {
    dx: Vec<f32>,
    /// Quanto o ponto está para dentro da borda.
    cobre: Vec<f32>,
    puxa: Vec<f32>,
    u: Vec<f32>,
    v: Vec<f32>,
}

pub struct Bola {
    amostra: Vec<Pixel>,
    linha: Linha,
    pintada: Option<usize>,
    fase_cor: f64,
    fase_respiro: f64,
    volta: f64,
    /// O quanto o "líquido" está mexido; demora a assentar depois da fala.
    agito: f32,
    pub raio_atual: f32,
}

impl Default for Bola {
    fn default() -> Self {
        Self {
            amostra: vec![[0.0; 4]; T * T],
            linha: Linha::default(),
            pintada: None,
            fase_cor: 0.0,
            fase_respiro: 0.0,
            volta: 0.0,
            agito: 0.0,
            raio_atual: 0.0,
        }
    }
}

fn pixel(c: Rgb) -> Pixel {
    [c[0] as f32, c[1] as f32, c[2] as f32, 0.0]
}

#[inline(always)]
fn mistura(cor: &mut Pixel, com: &Pixel, quanto: f32) {
    for i in 0..4 {
        cor[i] += (com[i] - cor[i]) * quanto;
    }
}

#[allow(clippy::manual_clamp, clippy::approx_constant)] // `max` e `min` deixam o processador fazer vários pontos por vez
impl Bola {
    pub fn mexendo(&self) -> bool {
        self.agito > 0.02 || self.volta.abs() > 0.02
    }

    fn pintar(&mut self, qual: usize) {
        self.pintada = Some(qual);
        let c: &Cor = &TODAS[qual];
        for (p, o) in self.amostra.iter_mut().zip(ORIGINAL.chunks_exact(3)) {
            if qual == 0 {
                *p = [o[0] as f32, o[1] as f32, o[2] as f32, 0.0];
            } else {
                let k = ((o[1] as f32 - VERDE_ESCURO) / (VERDE_CLARO - VERDE_ESCURO)).clamp(0.0, 1.0);
                *p = [c.tom(k, 0), c.tom(k, 1), c.tom(k, 2), 0.0];
            }
        }
    }

    /// `n`: lado do quadrado desenhado, começando na coluna `x0`. `nivel`: 0 (silêncio) a 1 (voz forte).
    /// A voz só aproxima e afasta (zoom); no silêncio, tudo volta ao degradê da imagem.
    #[allow(clippy::too_many_arguments)]
    pub fn desenhar(&mut self, saida: &mut Imagem, x0: usize, n: usize, raio: f32, nivel: f32, dt: f32, qual: usize) {
        if self.pintada != Some(qual) {
            self.pintar(qual);
        }
        let d = dt as f64;
        self.fase_respiro += d * TAU / 5.0; // uma respiração a cada 5 s
        let forca = nivel * 1.25;
        self.agito += (forca.min(1.0) - self.agito) * (1.0 - (-dt / if forca > self.agito { 0.18 } else { 1.0 }).exp());
        self.fase_cor += d * (0.5 + 1.6 * self.agito as f64);
        self.volta += d * 2.4 * self.agito as f64; // gira enquanto fala...
        self.volta -= TAU * (self.volta / TAU).round_ties_even();
        self.volta *= (-d * 1.1 * (1.0 - self.agito as f64 * 5.0).max(0.0)).exp(); // ...e volta pelo caminho mais curto

        let r = raio * (1.0 + 0.015 * self.fase_respiro.sin() as f32 + 0.30 * nivel);
        self.raio_atual = r;
        let giro = (self.volta + 0.06 * (self.fase_cor * 1.3).sin()) as f32;
        let (sg, cg) = giro.sin_cos();
        let centro = (n - 1) as f32 / 2.0;
        let mut gotas = [[0.0f32; 3]; GOTAS];
        for (i, g) in gotas.iter_mut().enumerate() {
            let f = self.fase_cor * (0.8 + 0.17 * i as f64) + i as f64 * 1.9;
            // o último número puxa para o amarelo ou para o vermelho
            *g = [
                0.55 * f.sin() as f32,
                0.60 * (f * 0.83 + i as f64).cos() as f32,
                if i % 2 == 0 { -0.62 } else { 0.55 } * self.agito,
            ];
        }
        let cor = &TODAS[qual];
        let grossura = (r * 0.022).max(1.2);
        let dentro = (r * (0.3 + 0.16 * nivel)).max(3.0); // a luz do lado cresce com a voz
        let luz = 0.16 * nivel;
        let escala = T as f32 / (2.0 * ALCANCE);
        let limite = T as f32 - 1.001;
        let agitada = self.agito > 0.004;
        let largura = saida.larg;

        let (brilho, fio, vidro) = (pixel(cor.brilho), cor.fio.map(pixel), cor.vidro.map(pixel));
        let l = &mut self.linha;
        for v in [&mut l.dx, &mut l.cobre, &mut l.puxa, &mut l.u, &mut l.v] {
            v.resize(n, 0.0);
        }
        for (x, dx) in l.dx.iter_mut().enumerate() {
            *dx = (x as f32 - centro) / r;
        }

        for y in 0..n {
            let py = y as f32 - centro;
            let dy = py / r;
            let linha = &mut saida.pontos[y * largura + x0..][..n];
            linha.fill(0);
            // Só o pedaço da linha que cai dentro do círculo.
            let meia = ((r + 0.5) * (r + 0.5) - py * py).max(0.0).sqrt();
            let de = (centro - meia).floor().max(0.0) as usize;
            let ate = ((centro + meia).ceil() as usize + 1).min(n);
            if de >= ate {
                continue;
            }
            let dxs = &l.dx[de..ate];
            let (cobres, puxas) = (&mut l.cobre[de..ate], &mut l.puxa[de..ate]);
            let (us, vs) = (&mut l.u[de..ate], &mut l.v[de..ate]);
            for (i, c) in cobres.iter_mut().enumerate() {
                let px = (de + i) as f32 - centro;
                *c = r - (px * px + py * py).sqrt() + 0.5; // borda suave
            }
            puxas.fill(0.0);
            if agitada {
                for g in &gotas {
                    let ey = dy - g[1];
                    let ey2 = ey * ey;
                    for (p, dx) in puxas.iter_mut().zip(dxs) {
                        let ex = dx - g[0];
                        let q = (1.0 - (ex * ex + ey2) * 1.25).max(0.0);
                        *p += g[2] * q * q;
                    }
                }
            }
            for (((u, v), dx), puxa) in us.iter_mut().zip(vs.iter_mut()).zip(dxs).zip(puxas.iter()) {
                let a = dx * cg - dy * sg + puxa;
                let b = dx * sg + dy * cg + puxa;
                // Mantém a amostra dentro do círculo da imagem.
                let m = a * a + b * b;
                let k = if m > 0.9 { 0.9487 / m.sqrt() } else { 1.0 };
                *u = ((a * k + ALCANCE) * escala - 0.5).max(0.0).min(limite);
                *v = ((b * k + ALCANCE) * escala - 0.5).max(0.0).min(limite);
            }
            for (i, ponto) in linha[de..ate].iter_mut().enumerate() {
                let cobre = cobres[i];
                if cobre <= 0.0 {
                    continue;
                }
                let fundo = cobre - 1.0;
                let cobre = cobre.min(1.0);
                let (dx, fx, fy) = (dxs[i], us[i], vs[i]);
                let (ix, iy) = (fx as usize, fy as usize);
                let (fx, fy) = (fx - ix as f32, fy - iy as f32);
                let q = &self.amostra[iy * T + ix..][..T + 2];
                let (a0, a1, b0, b1) = (&q[0], &q[1], &q[T], &q[T + 1]);
                let (p00, p10, p01, p11) = ((1.0 - fx) * (1.0 - fy), fx * (1.0 - fy), (1.0 - fx) * fy, fx * fy);
                let mut c: Pixel = [0.0; 4];
                for i in 0..4 {
                    c[i] = a0[i] * p00 + a1[i] * p10 + b0[i] * p01 + b1[i] * p11;
                }
                // Clareia com a voz, mais no alto à esquerda, onde a luz já está.
                mistura(&mut c, &brilho, (luz * (1.0 - 0.5 * (dx + dy))).max(0.0));
                if let Some(fio) = &fio {
                    let beira = 1.0 - fundo / grossura;
                    if beira > 0.0 {
                        mistura(&mut c, fio, beira.min(1.0) * 0.7);
                    }
                }
                if let Some(vidro) = &vidro {
                    // A luz fica no lado oposto ao brilho e se apaga para dentro, sem virar contorno.
                    let reflexo = 1.0 - fundo / dentro;
                    if reflexo > 0.0 {
                        let reflexo = reflexo.min(1.0);
                        let lado = ((dx + dy) * 0.7071).max(0.0);
                        mistura(&mut c, vidro, reflexo * reflexo * reflexo * (0.11 + 0.79 * lado * lado));
                    }
                }
                let canal = |v: f32| (v * cobre + 0.5) as i32 as u32;
                *ponto = ((cobre * 255.0 + 0.5) as i32 as u32) << 24 | canal(c[0]) << 16 | canal(c[1]) << 8 | canal(c[2]);
            }
        }
    }
}

/// A sombra é um pouco maior que a bolinha, desfocada e deslocada para baixo.
#[derive(Default)]
pub struct Sombra {
    pub img: Imagem,
    feita: f32,
}

#[allow(clippy::manual_clamp)]
impl Sombra {
    /// Devolve o quanto ela desce em relação ao centro da bolinha.
    pub fn desenhar(&mut self, r: f32) -> i32 {
        const FORCA: f32 = 0.42;
        let n = 2 * ((r * 1.34 / 8.0 + 1.0).ceil() as usize) * 8; // de 16 em 16, para não recriar a cada quadro
        if n != self.img.larg {
            self.img = Imagem::nova(n, n);
            self.feita = -1.0;
        }
        if (r - self.feita).abs() > 0.25 {
            self.feita = r;
            let (fora, borda, c) = (r * 1.26, r * 0.46, (n - 1) as f32 / 2.0);
            let mut forca = vec![0.0f32; n];
            for (y, linha) in self.img.pontos.chunks_exact_mut(n).enumerate() {
                let dy = y as f32 - c;
                let dy2 = dy * dy;
                for (x, f) in forca.iter_mut().enumerate() {
                    let dx = x as f32 - c;
                    let s = ((fora - (dx * dx + dy2).sqrt()) / borda).max(0.0).min(1.0);
                    *f = 255.0 * FORCA * s * s * (3.0 - 2.0 * s);
                }
                for (p, f) in linha.iter_mut().zip(&forca) {
                    // SAFETY: `f` vai de 0 a 107.
                    *p = (unsafe { f.to_int_unchecked::<i32>() } as u32) << 24;
                }
            }
        }
        (r * 0.11) as i32
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Grava alguns quadros para comparar ponto a ponto com a versão em C#: `NIX_QUADROS=<arquivo> cargo test gravar_quadros -- --ignored`
    #[test]
    #[ignore = "só para comparar com a outra versão"]
    fn gravar_quadros() {
        let mut saida = Vec::new();
        for cor in 0..TODAS.len() {
            let (mut b, mut img) = (Bola::default(), Imagem::nova(166, 166));
            for q in 0..60 {
                let nivel = if q < 40 { (q % 20) as f32 / 20.0 } else { 0.0 };
                b.desenhar(&mut img, 0, 166, 56.25, nivel, 0.016, cor);
                if q % 10 == 9 {
                    saida.extend(img.pontos.iter().flat_map(|p| p.to_le_bytes()));
                }
            }
        }
        std::fs::write(std::env::var_os("NIX_QUADROS").expect("diga o arquivo em NIX_QUADROS"), saida).unwrap();
    }

    /// Quanto custa cada quadro: `cargo test --release custo -- --ignored --nocapture`
    #[test]
    #[ignore = "medição de velocidade"]
    fn custo() {
        let vezes = 3000;
        let medir = |nome: &str, f: &mut dyn FnMut(usize)| {
            let t = std::time::Instant::now();
            (0..vezes).for_each(&mut *f);
            println!("{nome}: {:.0} milionésimos de segundo por quadro", t.elapsed().as_secs_f64() * 1e6 / vezes as f64);
        };
        let nivel = |q: usize| (q % 40) as f32 / 40.0;
        for cor in [0, 6, 8] {
            let (mut b, mut img) = (Bola::default(), Imagem::nova(166, 166));
            medir(TODAS[cor].nome, &mut |q| b.desenhar(&mut img, 0, 166, 56.25, nivel(q), 0.016, cor));
        }
        let mut s = Sombra::default();
        medir("Sombra", &mut |q| {
            s.desenhar(56.25 * (1.0 + 0.3 * nivel(q)));
        });
    }
}
