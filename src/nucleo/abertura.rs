//! A entrada: nasce pequenininha na borda, dá voltas pela tela toda, chega ao meio, se apresenta e voa para o lugar dela.
use super::sistema::Tela;
use super::suave::fala_simulada;
use super::voz::{Voz, Wav};
use std::f64::consts::PI;

const VARRE: f64 = 3.0;
const VOO: f64 = 1.0;

pub struct Abertura {
    tela: Tela,
    casa: (i32, i32),
    tamanho_final: f32,
    tamanho_no_meio: f32,
    /// Sem ela, a apresentação é só o texto na tela.
    voz: Option<Voz>,
    inicio: Option<f64>,
    fala_em: Option<f64>,
    voa_em: Option<f64>,
    soa: bool,
    pub onde: (f32, f32),
    pub tamanho: f32,
    pub pico: f32,
    pub acabou: bool,
    pub apresentando: bool,
}

fn macio(k: f64) -> f64 {
    let k = k.clamp(0.0, 1.0);
    k * k * k * (k * (k * 6.0 - 15.0) + 10.0)
}

impl Abertura {
    /// A voz do sistema demora um pouco para ficar pronta e chega depois.
    pub fn por_voz(&mut self, voz: Voz) {
        if self.fala_em.is_none() {
            self.voz = Some(voz);
        }
    }

    pub fn nova(tela: Tela, casa: (i32, i32), tamanho_final: f32, voz: Option<Voz>) -> Self {
        Self {
            tela,
            casa,
            tamanho_final,
            tamanho_no_meio: tamanho_final.max(1.5),
            voz,
            inicio: None,
            fala_em: None,
            voa_em: None,
            soa: false,
            onde: (0.0, 0.0),
            tamanho: 0.1,
            pico: 0.0,
            acabou: false,
            apresentando: false,
        }
    }

    /// Devolve o som quando for a hora de tocar. `calada`: só o texto, sem a voz.
    pub fn passo(&mut self, agora: f64, calada: bool) -> Option<Wav> {
        let t = agora - *self.inicio.get_or_insert(agora);
        let (l, a) = (self.tela.l as f64, self.tela.a as f64);
        let (cx, cy) = (self.tela.x as f64 + l / 2.0, self.tela.y as f64 + a / 2.0);
        self.pico = 0.0;
        if t < VARRE {
            // Espiral: começa na borda e vai fechando até o centro.
            let k = t / VARRE;
            let e = 0.35 * k + 0.65 * macio(k);
            let raio = (1.0 - e).powf(0.75);
            let ang = 2.7 + e * 2.0 * PI * 1.9;
            self.onde = ((cx + ang.cos() * l * 0.45 * raio) as f32, (cy + ang.sin() * a * 0.41 * raio) as f32);
            self.tamanho = (0.10 + 0.50 * e) as f32;
            return None;
        }
        let p = t - VARRE;
        let meio = self.tamanho_no_meio as f64;
        let Some(voa_em) = self.voa_em else {
            self.onde = (cx as f32, cy as f32);
            // Cresce passando um pouquinho do ponto e assenta.
            let q = (p / 0.65).min(1.0) - 1.0;
            self.tamanho = (0.60 + (meio - 0.60) * (1.0 + 2.2 * q * q * q + 1.2 * q * q)) as f32;
            let mut som = None;
            if self.fala_em.is_none() && p > if self.voz.is_some() || calada { 0.5 } else { 2.0 } {
                self.fala_em = Some(t);
                som = self.voz.as_mut().filter(|_| !calada).and_then(|v| v.wav.take());
                self.soa = som.is_some();
            }
            let Some(fala_em) = self.fala_em else {
                return None;
            };
            let f = t - fala_em;
            let dura = self.voz.as_ref().filter(|_| self.soa).map_or(1.8, |v| v.duracao);
            self.apresentando = f < dura + 0.2;
            if f < dura {
                self.pico = self.voz.as_ref().map_or_else(|| fala_simulada(f), |v| v.pico_em(f - 0.06));
            }
            if f > dura + 0.5 {
                self.voa_em = Some(t);
            }
            return som;
        };
        // Voo em curva até o canto escolhido.
        let v = macio((t - voa_em) / VOO);
        let (hx, hy) = (self.casa.0 as f64, self.casa.1 as f64);
        let (mx, my) = ((cx + hx) / 2.0, (cy + hy) / 2.0 - a * 0.22);
        let curva = |c: f64, m: f64, h: f64| ((1.0 - v) * (1.0 - v) * c + 2.0 * v * (1.0 - v) * m + v * v * h) as f32;
        self.onde = (curva(cx, mx, hx), curva(cy, my, hy));
        self.tamanho = self.tamanho_no_meio + (self.tamanho_final - self.tamanho_no_meio) * v as f32;
        self.acabou = t - voa_em >= VOO;
        None
    }
}
