//! O ícone perto do relógio, desenhado na cor escolhida.
use crate::nucleo::bola::Bola;
use crate::nucleo::imagem::Imagem;
use std::sync::OnceLock;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

/// O aviso que a janela recebe quando mexem no ícone.
pub const AVISO: u32 = WM_APP + 1;

/// O Windows avisa quando a barra de tarefas é refeita: os ícones precisam ser postos de novo.
pub fn barra_recriada() -> u32 {
    static MSG: OnceLock<u32> = OnceLock::new();
    // SAFETY: só pergunta o número do aviso.
    *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

pub struct Bandeja {
    dados: NOTIFYICONDATAW,
}

fn desenhar(cor: usize) -> HICON {
    const N: usize = 32;
    let mut img = Imagem::nova(N, N);
    Bola::default().desenhar(&mut img, 0, N, 14.5, 0.0, 0.0, cor);
    // SAFETY: as duas imagens têm N x N pontos; o Windows copia as duas para o ícone.
    unsafe {
        let corpo = CreateBitmap(N as i32, N as i32, 1, 32, Some(img.pontos.as_ptr().cast()));
        let mascara = CreateBitmap(N as i32, N as i32, 1, 1, Some([0u8; N * N / 8].as_ptr().cast()));
        let i = CreateIconIndirect(&ICONINFO {
            fIcon: true.into(),
            hbmMask: mascara,
            hbmColor: corpo,
            ..Default::default()
        });
        let _ = DeleteObject(corpo);
        let _ = DeleteObject(mascara);
        i.unwrap_or_default()
    }
}

impl Bandeja {
    pub fn nova(janela: HWND, cor: usize) -> Self {
        let mut dados = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: janela,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: AVISO,
            hIcon: desenhar(cor),
            ..Default::default()
        };
        for (d, l) in dados.szTip.iter_mut().zip("Nix".encode_utf16()) {
            *d = l;
        }
        let b = Self { dados };
        b.repor();
        b
    }
    pub fn repor(&self) {
        // SAFETY: a estrutura está completa e tem o tamanho certo.
        let _ = unsafe { Shell_NotifyIconW(NIM_ADD, &self.dados) };
    }
    pub fn tirar(&self) {
        // SAFETY: tira o mesmo ícone que foi posto.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &self.dados);
            let _ = DestroyIcon(self.dados.hIcon);
        }
    }
}
