//! Escreve um texto curto na imagem, com a letra que o sistema fornecer.
use super::cor::Rgb;
use super::imagem::Imagem;
use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};

pub struct Letra {
    fonte: FontVec,
    escala: PxScale,
}

impl Letra {
    /// `corpo`: tamanho da letra em pontos da tela, medido como nos programas de texto.
    pub fn nova(arquivo: Vec<u8>, corpo: f32) -> Option<Self> {
        let fonte = FontVec::try_from_vec(arquivo).ok()?;
        let escala = PxScale::from(corpo * fonte.height_unscaled() / fonte.units_per_em()?);
        Some(Self { fonte, escala })
    }

    pub fn largura(&self, texto: &str) -> f32 {
        let f = self.fonte.as_scaled(self.escala);
        let mut antes = None;
        texto
            .chars()
            .map(|c| {
                let g = f.glyph_id(c);
                let k = antes.replace(g).map_or(0.0, |a| f.kern(a, g));
                k + f.h_advance(g)
            })
            .sum()
    }

    /// Escreve centralizado em (cx, cy).
    pub fn escrever(&self, img: &mut Imagem, texto: &str, cx: f32, cy: f32, cor: Rgb, alfa: f32) {
        let f = self.fonte.as_scaled(self.escala);
        let mut x = cx - self.largura(texto) / 2.0;
        let y = cy + (f.ascent() + f.descent()) / 2.0;
        let mut antes = None;
        for c in texto.chars() {
            let g = f.glyph_id(c);
            x += antes.replace(g).map_or(0.0, |a| f.kern(a, g));
            if let Some(d) = self
                .fonte
                .outline_glyph(g.with_scale_and_position(self.escala, point(x, y)))
            {
                let b = d.px_bounds();
                d.draw(|px, py, cobre| {
                    img.misturar(
                        b.min.x as i32 + px as i32,
                        b.min.y as i32 + py as i32,
                        cor,
                        cobre * alfa,
                    )
                });
            }
            x += f.h_advance(g);
        }
    }
}
