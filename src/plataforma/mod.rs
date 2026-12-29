//! A parte de cada sistema: janelas, mouse, ícone perto do relógio e a leitura do som do app do Claude.
//! Na hora de compilar, só entra a do sistema escolhido: o programa do Windows não carrega nada do Linux, nem o contrário.
//!
//! Cada uma oferece `rodar(Opcoes)`: cria as janelas, implementa `nucleo::sistema::Sistema`, chama `App::quadro` no ritmo pedido,
//! avisa a `App` dos cliques e mantém o `Som` em dia.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::rodar;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::rodar;
