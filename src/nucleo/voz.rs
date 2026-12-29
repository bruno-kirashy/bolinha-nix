//! A apresentação falada: a gravação que vem no programa ou a voz do sistema. Aqui só se mede o volume, para a bolinha acompanhar.
use std::borrow::Cow;

/// Um WAV inteiro, com cabeçalho.
pub type Wav = Cow<'static, [u8]>;
/// Fala uma frase para dentro de um WAV. Sem voz em português no computador, devolve nada.
pub type Narrar = fn(&str) -> Option<Vec<u8>>;

pub static GRAVADA: &[u8] = include_bytes!("../../recursos/voz.wav");
const PASSO: f64 = 0.015;

pub struct Voz {
    /// Sai daqui na hora de tocar.
    pub wav: Option<Wav>,
    picos: Vec<f32>,
    pub duracao: f64,
}

impl Voz {
    /// WAV de 16 bits.
    pub fn nova(wav: Wav) -> Option<Self> {
        let n32 = |p: usize| Some(u32::from_le_bytes(wav.get(p..p + 4)?.try_into().ok()?) as usize);
        let canais = u16::from_le_bytes(wav.get(22..24)?.try_into().ok()?) as usize;
        let taxa = n32(24)?;
        let mut p = 12;
        while wav.get(p..p + 4)? != b"data" {
            p += 8 + n32(p + 4)?;
        }
        let dados = wav.get(p + 8..)?;
        let bloco = ((taxa * canais) as f64 * PASSO) as usize * 2;
        if bloco == 0 {
            return None;
        }
        let mut picos: Vec<f32> = dados
            .chunks(bloco)
            .map(|b| b.chunks_exact(2).map(|a| (i16::from_le_bytes([a[0], a[1]]) as f32 / 32768.0).abs()).fold(0.0, f32::max))
            .collect();
        // A voz termina em silêncio: não esperar por ele.
        while picos.len() > 1 && picos.last().is_some_and(|p| *p < 0.02) {
            picos.pop();
        }
        let duracao = picos.len() as f64 * PASSO;
        Some(Self { wav: Some(wav), picos, duracao })
    }

    pub fn pico_em(&self, t: f64) -> f32 {
        if t < 0.0 { 0.0 } else { self.picos.get((t / PASSO) as usize).copied().unwrap_or(0.0) }
    }
}
