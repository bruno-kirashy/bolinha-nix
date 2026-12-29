//! O que cada sistema precisa saber fazer. Para levar a Nix a outro sistema, basta escrever esta parte (veja `plataforma/`).
use super::atualizar::Baixar;
use super::imagem::Imagem;
use super::voz::{Narrar, Wav};
use std::ops::Range;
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Peso {
    Normal,
    /// Entre o normal e o negrito.
    Medio,
    Negrito,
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
    fn tocar(&mut self, wav: Wav);
    /// Uma letra, em TTF ou OTF. Sem ela, os textos não aparecem.
    fn fonte(&self, peso: Peso) -> Option<Vec<u8>>;
    /// Onde ficam `ajustes.txt` e `apresentacao.txt`.
    fn pasta(&self) -> PathBuf;
    /// Devolve ao sistema a memória que não está em uso.
    fn descansar(&mut self);

    // ---- telinhas (o guia e o Menu): uma janela comum, por cima das outras, que recebe o teclado

    /// A parte da tela livre da barra de tarefas onde o ponto está, e a escala dela.
    fn area_livre(&self, x: i32, y: i32) -> (Tela, f32);
    /// Cria a janela com esse lugar e tamanho. Ela só aparece no primeiro `telinha_desenhar`.
    fn telinha_abrir(&mut self, titulo: &str, lugar: Tela);
    /// Passa para a janela as linhas que mudaram; a imagem é do tamanho dela e não tem transparência.
    fn telinha_desenhar(&mut self, img: &Imagem, linhas: Range<usize>);
    fn telinha_mover(&mut self, x: i32, y: i32);
    /// Traz para a frente a que já está aberta.
    fn telinha_focar(&mut self);
    fn telinha_fechar(&mut self);

    // ---- o que muda de um sistema para outro

    /// O nome dele, para "Abrir junto com o ...".
    fn nome(&self) -> &'static str;
    /// Se a Nix abre junto com ele.
    fn com_sistema(&self) -> bool;
    fn mudar_com_sistema(&mut self, ligar: bool);
    /// A cor escolhida mudou: o ícone perto do relógio acompanha.
    fn pintar_icone(&mut self, cor: usize);
    /// A voz do sistema. Roda fora da linha principal.
    fn narrador(&self) -> Narrar;
    /// Como baixar da internet. Roda fora da linha principal.
    fn internet(&self) -> Baixar;
    /// Como se chama, nas versões publicadas, o arquivo deste sistema.
    fn arquivo(&self) -> &'static str;
    /// Onde está o programa aberto.
    fn programa(&self) -> PathBuf;
    /// Abre uma página no navegador.
    fn abrir_pagina(&mut self, endereco: &str);
    /// Depois de uma atualização: abre o programa novo (com `--atualizada`) e fecha este.
    fn reabrir(&mut self);
}
