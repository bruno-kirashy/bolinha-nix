//! O menu do botão direito, na bolinha e no ícone perto do relógio.
use crate::nucleo::app::Acao;
use std::cell::Cell;
use std::time::Instant;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{RDW_ALLCHILDREN, RDW_ERASE, RDW_FRAME, RDW_INVALIDATE, RDW_UPDATENOW, RedrawWindow};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR};

const DESENHAR: usize = 2;
thread_local! { static ABERTO_EM: Cell<Option<Instant>> = const { Cell::new(None) }; }

pub fn abrir(janela: HWND, opcoes: &[(Acao, &str)]) -> Option<Acao> {
    // SAFETY: tudo é criado, usado e devolvido aqui mesmo.
    unsafe {
        let m = CreatePopupMenu().ok()?;
        for (i, (acao, nome)) in opcoes.iter().enumerate() {
            if *acao == Acao::Fechar {
                let _ = AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null());
            }
            let _ = AppendMenuW(m, MF_STRING, i + 1, &HSTRING::from(*nome));
        }
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        // O menu precisa do foco para fechar ao clicar fora; depois o foco volta para onde estava.
        let antes = GetForegroundWindow();
        let _ = SetForegroundWindow(janela);
        ABERTO_EM.set(Some(Instant::now()));
        SetTimer(janela, DESENHAR, 15, None);
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, janela, None).0;
        let _ = KillTimer(janela, DESENHAR);
        ABERTO_EM.set(None);
        let _ = DestroyMenu(m);
        if !antes.is_invalid() && GetForegroundWindow() == janela {
            let _ = SetForegroundWindow(antes);
        }
        opcoes.get((r as usize).wrapping_sub(1)).map(|o| o.0)
    }
}

/// Em algumas versões do Windows 11 (vista na 26300), o menu abre em branco e cada opção só aparece quando o mouse passa.
/// Mandar desenhar sem parar nos primeiros instantes faz ele já surgir com as letras.
pub fn redesenhar() {
    extern "system" fn uma(h: HWND, _: LPARAM) -> BOOL {
        let mut nome = [0u16; 16];
        // SAFETY: só olha as janelas da nossa linha e pede para o Windows desenhar as de menu.
        unsafe {
            let n = GetClassNameW(h, &mut nome) as usize;
            if IsWindowVisible(h).as_bool() && String::from_utf16_lossy(&nome[..n]) == "#32768" {
                let _ = RedrawWindow(h, None, None, RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW | RDW_FRAME);
            }
        }
        TRUE
    }
    if ABERTO_EM.get().is_some_and(|t| t.elapsed().as_millis() < 700) {
        // SAFETY: a função acima não guarda nada.
        let _ = unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(uma), LPARAM(0)) };
    }
}
