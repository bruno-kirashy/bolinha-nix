//! A Nix no Linux: ainda não foi feita. Tudo em `nucleo/` já compila para Linux; falta só esta parte.
//!
//! O que escrever aqui (os nomes são os de `nucleo::sistema::Sistema`):
//! - `mostrar`, `esconder`, `para_frente`: uma janela sem moldura e transparente por `Camada`, sempre por cima, que não tira o
//!   foco. A imagem já vem pronta em `0xAARRGGBB` com a transparência aplicada. No X11, uma janela de 32 bits sem gerenciador;
//!   no Wayland, o protocolo `wlr-layer-shell` (nem todo ambiente tem).
//! - `Sombra` e `Gota` deixam o clique passar; a `Bolinha` só recebe o clique onde há desenho (região de entrada da janela).
//! - `mouse`, `tela_de`, `escala`, `segurar_mouse`, `seta`: o mouse e o monitor.
//! - `tocar`, `fonte`, `pasta`, `descansar`: som da apresentação, uma letra em negrito, `~/.config/nix` e liberar memória.
//! - Som: ler só o VOLUME dos programas do app do Claude (PipeWire ou PulseAudio) e preencher `Som`. Conversa por voz é o app
//!   com o microfone E o alto-falante abertos ao mesmo tempo. Nunca gravar nem guardar o áudio.
//! - Ícone perto do relógio com as opções de `App::menu`.
use crate::nucleo::app::Opcoes;

pub fn rodar(_: Opcoes) {
    eprintln!(
        "A Nix ainda não funciona no Linux. A parte que falta está explicada em src/plataforma/linux/mod.rs."
    );
    std::process::exit(1);
}
