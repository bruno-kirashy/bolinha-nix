//! Transforma o volume em movimento macio: sobe rápido, desce devagar e nunca dá tranco.

#[derive(Default)]
pub struct Suave {
    env: f32,
    vel: f32,
    /// 0 = silêncio, 1 = voz forte.
    pub nivel: f32,
}

impl Suave {
    pub fn passo(&mut self, pico: f32, dt: f32) {
        let db = if pico > 1e-6 {
            20.0 * pico.log10()
        } else {
            -120.0
        };
        let alvo = ((db + 42.0) / 42.0).clamp(0.0, 1.0);
        self.env +=
            (alvo - self.env) * (1.0 - (-dt / if alvo > self.env { 0.045 } else { 0.20 }).exp());
        const W: f32 = 17.0; // mola sem balanço
        for _ in 0..2 {
            let h = dt / 2.0;
            self.vel += (W * W * (self.env - self.nivel) - 2.0 * W * self.vel) * h;
            self.nivel += self.vel * h;
        }
        self.nivel = self.nivel.clamp(0.0, 1.1);
    }
}

/// Aproxima `valor` de `alvo` no tempo dado, sem depender de quantos quadros por segundo há.
pub fn aproximar(valor: &mut f32, alvo: f32, dt: f32, tempo: f32) {
    *valor += (alvo - *valor) * (1.0 - (-dt / tempo).exp());
}

/// Fala de mentira, para ver o movimento sem conversa: sílabas, frases e pausas.
pub fn fala_simulada(t: f64) -> f32 {
    if t % 9.0 > 5.5 {
        return 0.0;
    }
    let silaba = (t * 9.1 + (t * 2.3).sin()).sin().abs().powf(1.5);
    let frase = 0.45 + 0.55 * ((t * 1.7).sin() * (t * 0.9 + 1.0).sin()).abs();
    (0.45 * silaba * frase) as f32
}
