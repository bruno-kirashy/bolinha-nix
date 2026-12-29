//! Nix: a bolinha que reage à voz da assistente no app do Claude.
//! Só lê o medidor de volume que o sistema mantém para cada programa. Não captura, não grava e não envia áudio. Não usa IA.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod nucleo;
mod plataforma;

use nucleo::app::Opcoes;

// --escondida        abre só no ícone perto do relógio (é assim que ela abre junto com o Windows)
// --guia             mostra o guia da primeira vez
// --atualizada       abre depois de uma atualização, quando a versão antiga terminar de fechar
// --demo             mostra a bolinha com uma fala simulada, sem precisar de conversa
// --teste            convive com outra Nix aberta, para testar sem fechar a que está em uso
// --registro <arq>   anota só números (volume e estado) para conferir a reação
fn main() {
    let mut op = Opcoes::default();
    let mut args = std::env::args_os().skip(1);
    while let Some(a) = args.next() {
        match a.to_str() {
            Some("--demo") => op.demo = true,
            Some("--teste") => op.teste = true,
            Some("--escondida") => op.escondida = true,
            Some("--guia") => op.guia = true,
            Some("--atualizada") => op.atualizada = true,
            Some("--registro") => op.registro = args.next().map(Into::into),
            _ => {}
        }
    }
    plataforma::rodar(op);
}
