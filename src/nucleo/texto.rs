//! Escreve textos na imagem, com a letra que o sistema fornecer.
use super::cor::Rgb;
use super::imagem::Imagem;
use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};
use std::rc::Rc;

#[derive(Clone)]
pub struct Letra {
    fonte: Rc<FontVec>,
    escala: PxScale,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lado {
    Esquerda,
    Meio,
    Direita,
}

impl Letra {
    pub fn nova(arquivo: Vec<u8>) -> Option<Self> {
        let fonte = Rc::new(FontVec::try_from_vec(arquivo).ok()?);
        fonte.units_per_em()?;
        Some(Self {
            fonte,
            escala: PxScale::from(1.0),
        })
    }

    /// A mesma letra em outro tamanho, em pontos da tela, medido como nos programas de texto.
    pub fn com_corpo(&self, corpo: f32) -> Self {
        let escala = PxScale::from(corpo * self.fonte.height_unscaled() / self.fonte.units_per_em().unwrap_or(1000.0));
        Self {
            fonte: self.fonte.clone(),
            escala,
        }
    }

    /// De uma linha à outra.
    pub fn altura(&self) -> f32 {
        let f = self.fonte.as_scaled(self.escala);
        f.height() + f.line_gap()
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

    /// Divide nas palavras para caber em `larg`.
    pub fn quebrar(&self, texto: &str, larg: f32) -> Vec<String> {
        let mut linhas = vec![String::new()];
        for palavra in texto.split_whitespace() {
            let atual = linhas.last_mut().unwrap();
            let junto = if atual.is_empty() { palavra.to_string() } else { format!("{atual} {palavra}") };
            if atual.is_empty() || self.largura(&junto) <= larg {
                *atual = junto;
            } else {
                linhas.push(palavra.into());
            }
        }
        linhas
    }

    /// `x`: a ponta ou o meio, conforme o `lado`. `cy`: o meio da linha.
    #[allow(clippy::too_many_arguments)]
    pub fn escrever(&self, img: &mut Imagem, texto: &str, x: f32, cy: f32, lado: Lado, cor: Rgb, alfa: f32) {
        let f = self.fonte.as_scaled(self.escala);
        let mut x = match lado {
            Lado::Esquerda => x,
            Lado::Meio => x - self.largura(texto) / 2.0,
            Lado::Direita => x - self.largura(texto),
        };
        let y = (cy + (f.ascent() + f.descent()) / 2.0).round(); // a base num ponto inteiro deixa a letra nítida
        let mut antes = None;
        for c in texto.chars() {
            let g = f.glyph_id(c);
            x += antes.replace(g).map_or(0.0, |a| f.kern(a, g));
            if let Some(d) = self.fonte.outline_glyph(g.with_scale_and_position(self.escala, point(x, y))) {
                let b = d.px_bounds();
                // A raiz engrossa de leve a beirada: letra clara em fundo escuro parece mais fina do que é.
                d.draw(|px, py, cobre| img.misturar(b.min.x as i32 + px as i32, b.min.y as i32 + py as i32, cor, cobre.max(0.0).powf(0.8) * alfa));
            }
            x += f.h_advance(g);
        }
    }
}
