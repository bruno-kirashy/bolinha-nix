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

pub struct Bola {
    amostra: Vec<[f32; 3]>,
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
            amostra: vec![[0.0; 3]; T * T],
            pintada: None,
            fase_cor: 0.0,
            fase_respiro: 0.0,
            volta: 0.0,
            agito: 0.0,
            raio_atual: 0.0,
        }
    }
}

fn mistura(cor: &mut [f32; 3], com: Rgb, quanto: f32) {
    for i in 0..3 {
        cor[i] += (com[i] as f32 - cor[i]) * quanto;
    }
}

impl Bola {
    pub fn mexendo(&self) -> bool {
        self.agito > 0.02 || self.volta.abs() > 0.02
    }

    fn pintar(&mut self, qual: usize) {
        self.pintada = Some(qual);
        let c: &Cor = &TODAS[qual];
        for (p, o) in self.amostra.iter_mut().zip(ORIGINAL.chunks_exact(3)) {
            if qual == 0 {
                *p = [o[0] as f32, o[1] as f32, o[2] as f32];
            } else {
                let k =
                    ((o[1] as f32 - VERDE_ESCURO) / (VERDE_CLARO - VERDE_ESCURO)).clamp(0.0, 1.0);
                *p = [c.tom(k, 0), c.tom(k, 1), c.tom(k, 2)];
            }
        }
    }

    /// `n`: lado do quadrado desenhado, começando na coluna `x0`. `nivel`: 0 (silêncio) a 1 (voz forte).
    /// A voz só aproxima e afasta (zoom); no silêncio, tudo volta ao degradê da imagem.
    #[allow(clippy::too_many_arguments)]
    pub fn desenhar(
        &mut self,
        saida: &mut Imagem,
        x0: usize,
        n: usize,
        raio: f32,
        nivel: f32,
        dt: f32,
        qual: usize,
    ) {
        if self.pintada != Some(qual) {
            self.pintar(qual);
        }
        let d = dt as f64;
        self.fase_respiro += d * TAU / 5.0; // uma respiração a cada 5 s
        let forca = nivel * 1.25;
        self.agito += (forca.min(1.0) - self.agito)
            * (1.0 - (-dt / if forca > self.agito { 0.18 } else { 1.0 }).exp());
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

        for y in 0..n {
            let py = y as f32 - centro;
            let dy = py / r;
            let linha = &mut saida.pontos[y * largura + x0..][..n];
            for (x, ponto) in linha.iter_mut().enumerate() {
                let px = x as f32 - centro;
                let mut cobre = r - (px * px + py * py).sqrt() + 0.5; // borda suave
                if cobre <= 0.0 {
                    *ponto = 0;
                    continue;
                }
                let fundo = cobre - 1.0;
                cobre = cobre.min(1.0);
                let dx = px / r;
                let mut puxa = 0.0;
                if agitada {
                    for g in &gotas {
                        let (ex, ey) = (dx - g[0], dy - g[1]);
                        let q = 1.0 - (ex * ex + ey * ey) * 1.25;
                        if q > 0.0 {
                            puxa += g[2] * q * q;
                        }
                    }
                }
                let mut u = dx * cg - dy * sg + puxa;
                let mut v = dx * sg + dy * cg + puxa;
                // Mantém a amostra dentro do círculo da imagem.
                let m = u * u + v * v;
                if m > 0.9 {
                    let m = 0.9487 / m.sqrt();
                    u *= m;
                    v *= m;
                }
                let fx = ((u + ALCANCE) * escala - 0.5).clamp(0.0, limite);
                let fy = ((v + ALCANCE) * escala - 0.5).clamp(0.0, limite);
                let (ix, iy) = (fx as usize, fy as usize);
                let (fx, fy) = (fx - ix as f32, fy - iy as f32);
                let a = &self.amostra[iy * T + ix..][..2];
                let b = &self.amostra[(iy + 1) * T + ix..][..2];
                let (p00, p10, p01, p11) = (
                    (1.0 - fx) * (1.0 - fy),
                    fx * (1.0 - fy),
                    (1.0 - fx) * fy,
                    fx * fy,
                );
                let mut c = [0.0f32; 3];
                for i in 0..3 {
                    c[i] = a[0][i] * p00 + a[1][i] * p10 + b[0][i] * p01 + b[1][i] * p11;
                }
                // Clareia com a voz, mais no alto à esquerda, onde a luz já está.
                mistura(&mut c, cor.brilho, (luz * (1.0 - 0.5 * (dx + dy))).max(0.0));
                if let Some(fio) = cor.fio {
                    let beira = 1.0 - fundo / grossura;
                    if beira > 0.0 {
                        mistura(&mut c, fio, beira.min(1.0) * 0.7);
                    }
                }
                if let Some(vidro) = cor.vidro {
                    // A luz fica no lado oposto ao brilho e se apaga para dentro, sem virar contorno.
                    let reflexo = 1.0 - fundo / dentro;
                    if reflexo > 0.0 {
                        let reflexo = reflexo.min(1.0);
                        let lado = ((dx + dy) * 0.7071).max(0.0);
                        mistura(
                            &mut c,
                            vidro,
                            reflexo * reflexo * reflexo * (0.11 + 0.79 * lado * lado),
                        );
                    }
                }
                let canal = |v: f32| (v * cobre + 0.5) as u32;
                *ponto = ((cobre * 255.0 + 0.5) as u32) << 24
                    | canal(c[0]) << 16
                    | canal(c[1]) << 8
                    | canal(c[2]);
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
            for (i, p) in self.img.pontos.iter_mut().enumerate() {
                let (dx, dy) = ((i % n) as f32 - c, (i / n) as f32 - c);
                let d2 = dx * dx + dy * dy;
                *p = if d2 >= fora * fora {
                    0
                } else {
                    let s = ((fora - d2.sqrt()) / borda).min(1.0);
                    ((255.0 * FORCA * s * s * (3.0 - 2.0 * s)) as u32) << 24
                };
            }
        }
        (r * 0.11) as i32
    }
}
