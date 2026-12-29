//! A janela do guia e do Menu: sem moldura, por cima das outras, com o teclado. O desenho já vem pronto da parte comum.
use super::com;
use crate::nucleo::imagem::Imagem;
use crate::nucleo::sistema::Tela;
use crate::nucleo::telinha::Tecla;
use std::cell::Cell;
use std::ops::Range;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, w};

thread_local! { static DESENHAR_TUDO: Cell<bool> = const { Cell::new(true) }; }

pub struct JanelaDaTelinha {
    pub hwnd: HWND,
    visivel: bool,
}

pub fn registrar() {
    let c = WNDCLASSW {
        style: CS_DROPSHADOW,
        lpfnWndProc: Some(janela),
        lpszClassName: w!("NixTelinha"),
        ..Default::default()
    };
    // SAFETY: o nome é fixo e a função vive para sempre.
    unsafe { RegisterClassW(&c) };
}

impl JanelaDaTelinha {
    pub fn nova(titulo: &str, t: Tela, icone: HICON) -> Self {
        // SAFETY: a classe já foi registrada; o arredondado só existe no Windows 11 e nos outros não faz nada.
        let redonda = DWMWCP_ROUND;
        let hwnd = unsafe {
            let h = CreateWindowExW(
                WS_EX_TOPMOST,
                w!("NixTelinha"),
                &HSTRING::from(titulo),
                WS_POPUP | WS_SYSMENU,
                t.x,
                t.y,
                t.l,
                t.a,
                None,
                None,
                None,
                None,
            )
            .unwrap_or_default();
            let _ = DwmSetWindowAttribute(h, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const redonda).cast(), 4);
            h
        };
        let j = Self { hwnd, visivel: false };
        j.pintar(icone);
        j
    }

    pub fn pintar(&self, icone: HICON) {
        for qual in [ICON_SMALL, ICON_BIG] {
            // SAFETY: o ícone é da bandeja e continua vivo enquanto a janela existir.
            unsafe { SendMessageW(self.hwnd, WM_SETICON, WPARAM(qual as usize), LPARAM(icone.0 as isize)) };
        }
    }

    pub fn desenhar(&mut self, img: &Imagem, mut linhas: Range<usize>) {
        if !self.visivel {
            self.visivel = true;
            // SAFETY: mostra a nossa janela.
            let _ = unsafe { ShowWindow(self.hwnd, SW_SHOW) };
            self.focar();
        }
        if DESENHAR_TUDO.replace(false) {
            linhas = 0..img.alt;
        }
        if linhas.is_empty() {
            return;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: img.larg as i32,
                biHeight: -(linhas.len() as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let pontos = &img.pontos[linhas.start * img.larg..linhas.end * img.larg];
        let n = linhas.len() as u32;
        // SAFETY: `info` descreve exatamente os pontos passados.
        unsafe {
            let dc = GetDC(self.hwnd);
            SetDIBitsToDevice(dc, 0, linhas.start as i32, img.larg as u32, n, 0, 0, 0, n, pontos.as_ptr().cast(), &info, DIB_RGB_COLORS);
            ReleaseDC(self.hwnd, dc);
        }
    }

    pub fn mover(&self, x: i32, y: i32) {
        // SAFETY: só muda a nossa janela de lugar.
        let _ = unsafe { SetWindowPos(self.hwnd, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
    }
    pub fn focar(&self) {
        // SAFETY: traz a nossa janela para a frente.
        let _ = unsafe { SetForegroundWindow(self.hwnd) };
    }
}

impl Drop for JanelaDaTelinha {
    fn drop(&mut self) {
        DESENHAR_TUDO.set(true);
        // SAFETY: devolve o que `nova` criou.
        let _ = unsafe { DestroyWindow(self.hwnd) };
    }
}

extern "system" fn janela(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = (l.0 as i16 as i32, (l.0 >> 16) as i16 as i32);
    match msg {
        WM_PAINT => {
            // Os pontos vão no próximo quadro, que chega em instantes.
            DESENHAR_TUDO.set(true);
            // SAFETY: avisa ao Windows que não há mais nada a pintar.
            let _ = unsafe { ValidateRect(h, None) };
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_SETCURSOR if l.0 as u32 & 0xffff == HTCLIENT => return LRESULT(1), // a seta é escolhida em `Sistema::seta`
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: h,
                ..Default::default()
            };
            // SAFETY: pede o aviso de quando o mouse sair.
            let _ = unsafe { TrackMouseEvent(&mut t) };
            com(|n, _| n.app.telinha_mover(x, y, &mut n.win));
        }
        WM_MOUSELEAVE => drop(com(|n, _| n.app.telinha_sair())),
        WM_LBUTTONDOWN => {
            // SAFETY: a janela é desta linha de execução.
            unsafe { SetCapture(h) };
            com(|n, agora| n.app.telinha_apertar(x, y, agora, &mut n.win));
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            com(|n, _| n.app.telinha_soltar());
            if msg == WM_LBUTTONUP {
                // SAFETY: devolve o mouse.
                let _ = unsafe { ReleaseCapture() };
            }
        }
        WM_MOUSEWHEEL => drop(com(|n, agora| n.app.telinha_roda((w.0 >> 16) as i16 > 0, agora))),
        WM_KEYDOWN => {
            // SAFETY: só pergunta se a tecla está apertada.
            let volta = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
            let t = match VIRTUAL_KEY(w.0 as u16) {
                VK_RIGHT | VK_NEXT => Tecla::Direita,
                VK_LEFT | VK_PRIOR => Tecla::Esquerda,
                VK_TAB if volta => Tecla::Cima,
                VK_DOWN | VK_TAB => Tecla::Baixo,
                VK_UP => Tecla::Cima,
                VK_SPACE => Tecla::Espaco,
                VK_RETURN => Tecla::Entra,
                VK_ESCAPE => Tecla::Sai,
                _ => return LRESULT(0),
            };
            com(|n, agora| n.app.telinha_tecla(t, agora, &mut n.win));
        }
        WM_CLOSE => drop(com(|n, agora| n.app.telinha_fechar(agora, &mut n.win))),
        // SAFETY: repassa ao Windows o que não é nosso.
        _ => return unsafe { DefWindowProcW(h, msg, w, l) },
    }
    LRESULT(0)
}
