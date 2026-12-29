//! O que cada sistema precisa saber fazer. Para levar a Nix a outro sistema, basta escrever esta parte (veja `plataforma/`).
use super::imagem::Imagem;
use std::path::PathBuf;

/// Cada camada é uma janelinha transparente, sempre por cima e que nunca tira o foco do programa em uso.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Camada {
    /// Recebe o mouse, mas só onde há desenho.
    Bolinha,
    /// Fica atrás da bolinha; o clique passa por ela.
    Sombra,
    /// O rastro da entrada; o clique passa por ela.
    Gota(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Tela {
    pub x: i32,
    pub y: i32,
    pub l: i32,
    pub a: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seta {
    Normal,
    Mao,
    Mover,
}

pub trait Sistema {
    /// Onde o mouse está, em pontos da tela.
    fn mouse(&self) -> (i32, i32);
    /// A tela inteira onde o ponto está (ou a mais perto).
    fn tela_de(&self, x: i32, y: i32) -> Tela;
    /// Escala da tela onde a bolinha está: 1 = 100%.
    fn escala(&self) -> f32;
    /// Desenha a camada com o canto em (x, y) e a mostra se estiver escondida.
    fn mostrar(&mut self, c: Camada, img: &Imagem, x: i32, y: i32, opacidade: f32);
    fn esconder(&mut self, c: Camada);
    /// Volta a ficar por cima das outras janelas, sem tirar o foco de ninguém.
    fn para_frente(&mut self);
    /// Enquanto arrasta, o mouse continua com a bolinha mesmo fora dela.
    fn segurar_mouse(&mut self, sim: bool);
    fn seta(&mut self, s: Seta);
    /// De quantos em quantos milésimos chamar `App::quadro`.
    fn ritmo(&mut self, ms: u32);
    /// Toca um WAV sem travar a animação.
    fn tocar(&mut self, wav: &'static [u8]);
    /// Uma letra em negrito, em TTF ou OTF, para a frase da apresentação. Sem ela, a frase não aparece.
    fn fonte(&self) -> Option<Vec<u8>>;
    /// Onde ficam `ajustes.txt` e `apresentacao.txt`.
    fn pasta(&self) -> PathBuf;
    /// Devolve ao sistema a memória que não está em uso.
    fn descansar(&mut self);
}
