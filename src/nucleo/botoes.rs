//! Os botões que aparecem embaixo da bolinha quando o mouse passa.
use super::cor::Rgb;
use super::imagem::{Imagem, Ret, arredondado};
use tiny_skia::{PathBuilder, Transform};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Botao {
    Cadeado,
    Menor,
    Maior,
    Mover,
    Minimizar,
}

pub const TODOS: [Botao; 5] = [
    Botao::Cadeado,
    Botao::Menor,
    Botao::Maior,
    Botao::Mover,
    Botao::Minimizar,
];

/// Cada desenho é centrado em (0, 0) e tem cerca de 14 pontos de largura.
pub fn desenhar(
    img: &mut Imagem,
    b: Botao,
    trancada: bool,
    cor: Rgb,
    alfa: f32,
    cx: f32,
    cy: f32,
    dpi: f32,
) {
    let t = Transform::from_row(dpi, 0.0, 0.0, dpi, cx, cy);
    let mut p = PathBuilder::new();
    let mut linha = |pontos: &[(f32, f32)]| {
        p.move_to(pontos[0].0, pontos[0].1);
        for q in &pontos[1..] {
            p.line_to(q.0, q.1);
        }
    };
    match b {
        Botao::Menor => linha(&[(-5.5, 0.0), (5.5, 0.0)]),
        Botao::Maior => {
            linha(&[(-5.5, 0.0), (5.5, 0.0)]);
            linha(&[(0.0, -5.5), (0.0, 5.5)]);
        }
        Botao::Minimizar => {
            linha(&[(0.0, -6.5), (0.0, 2.0)]);
            linha(&[(-3.8, -1.6), (0.0, 2.2), (3.8, -1.6)]);
            linha(&[(-5.5, 6.0), (5.5, 6.0)]);
        }
        Botao::Mover => {
            linha(&[(-7.0, 0.0), (7.0, 0.0)]);
            linha(&[(0.0, -7.0), (0.0, 7.0)]);
            linha(&[(-2.4, -4.8), (0.0, -7.2), (2.4, -4.8)]);
            linha(&[(4.8, -2.4), (7.2, 0.0), (4.8, 2.4)]);
            linha(&[(2.4, 4.8), (0.0, 7.2), (-2.4, 4.8)]);
            linha(&[(-4.8, 2.4), (-7.2, 0.0), (-4.8, -2.4)]);
        }
        Botao::Cadeado => {
            if let Some(corpo) = arredondado(Ret::novo(-6.0, -1.0, 12.0, 8.5), 2.0) {
                img.preencher_em(&corpo, cor, alfa, t);
            }
            const R: f32 = 3.8;
            const K: f32 = R * 0.552_284_8;
            let x = if trancada { -3.8 } else { 1.2 }; // aberto: a argola fica para o lado
            p.move_to(x, -1.0);
            p.line_to(x, -3.7);
            p.cubic_to(x, -3.7 - K, x + R - K, -7.5, x + R, -7.5);
            p.cubic_to(x + R + K, -7.5, x + 2.0 * R, -3.7 - K, x + 2.0 * R, -3.7);
            if trancada {
                p.line_to(x + 2.0 * R, -1.0);
            }
        }
    }
    if let Some(forma) = p.finish() {
        img.riscar(&forma, cor, alfa, 1.9, t);
    }
}
