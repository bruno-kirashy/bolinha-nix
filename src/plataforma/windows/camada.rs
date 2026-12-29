//! Uma janela sem moldura, transparente, sempre por cima e que não rouba o foco.
use crate::nucleo::imagem::Imagem;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

pub struct Janelinha {
    pub hwnd: HWND,
    dc: HDC,
    bmp: HBITMAP,
    antigo: HGDIOBJ,
    pontos: *mut u32,
    larg: usize,
    alt: usize,
    visivel: bool,
}

pub fn registrar(f: WNDPROC) {
    let c = WNDCLASSW {
        lpfnWndProc: f,
        lpszClassName: w!("Nix"),
        ..Default::default()
    };
    // SAFETY: o nome é fixo e a função vive para sempre.
    unsafe { RegisterClassW(&c) };
}

impl Janelinha {
    /// `clicavel`: sem isso, o clique passa direto por ela.
    pub fn nova(clicavel: bool) -> Self {
        let mut ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        if !clicavel {
            ex |= WS_EX_TRANSPARENT;
        }
        // Nasce escondida: visível e ainda vazia, ela seguraria os cliques do canto da tela (aconteceu na versão em C#, até a 1.5.1).
        // SAFETY: a classe já foi registrada.
        let (hwnd, dc) = unsafe {
            (
                CreateWindowExW(ex, w!("Nix"), w!("Nix"), WS_POPUP, 0, 0, 0, 0, None, None, None, None),
                CreateCompatibleDC(None),
            )
        };
        Self {
            hwnd: hwnd.unwrap_or_default(),
            dc,
            bmp: HBITMAP::default(),
            antigo: HGDIOBJ::default(),
            pontos: std::ptr::null_mut(),
            larg: 0,
            alt: 0,
            visivel: false,
        }
    }

    fn medir(&mut self, larg: usize, alt: usize) -> bool {
        if (larg, alt) == (self.larg, self.alt) {
            return !self.pontos.is_null();
        }
        self.soltar_desenho();
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: larg as i32,
                biHeight: -(alt as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut mem = std::ptr::null_mut();
        // SAFETY: `info` descreve larg x alt pontos de 32 bits; `mem` passa a apontar para eles.
        unsafe {
            let Ok(b) = CreateDIBSection(self.dc, &info, DIB_RGB_COLORS, &mut mem, None, 0) else {
                return false;
            };
            self.antigo = SelectObject(self.dc, b);
            self.bmp = b;
        }
        self.pontos = mem.cast();
        (self.larg, self.alt) = (larg, alt);
        !self.pontos.is_null()
    }

    fn soltar_desenho(&mut self) {
        if !self.pontos.is_null() {
            // SAFETY: devolve o que `medir` criou.
            unsafe {
                SelectObject(self.dc, self.antigo);
                let _ = DeleteObject(self.bmp);
            }
            self.pontos = std::ptr::null_mut();
            (self.larg, self.alt) = (0, 0);
        }
    }

    pub fn mostrar(&mut self, img: &Imagem, x: i32, y: i32, opacidade: f32, atras_de: Option<HWND>) {
        if !self.medir(img.larg, img.alt) {
            return;
        }
        let mistura = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: (255.0 * opacidade.clamp(0.0, 1.0)) as u8,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        };
        // SAFETY: `medir` garantiu espaço para larg x alt pontos.
        unsafe {
            std::ptr::copy_nonoverlapping(img.pontos.as_ptr(), self.pontos, img.pontos.len());
            let tam = SIZE {
                cx: img.larg as i32,
                cy: img.alt as i32,
            };
            let _ = UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&POINT { x, y }),
                Some(&tam),
                self.dc,
                Some(&POINT::default()),
                COLORREF(0),
                Some(&mistura),
                ULW_ALPHA,
            );
        }
        if !self.visivel {
            self.visivel = true;
            self.por(atras_de.unwrap_or(HWND_TOPMOST));
        }
    }

    /// Mostra logo atrás de outra janela (ou por cima de todas), sem ativar.
    pub fn por(&self, depois_de: HWND) {
        // SAFETY: só muda a ordem da nossa janela.
        let _ = unsafe { SetWindowPos(self.hwnd, depois_de, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW) };
    }

    pub fn esconder(&mut self) {
        self.visivel = false;
        // SAFETY: só esconde a nossa janela.
        let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
    }
}

impl Drop for Janelinha {
    fn drop(&mut self) {
        self.soltar_desenho();
        // SAFETY: devolve o que `nova` criou.
        unsafe {
            let _ = DeleteDC(self.dc);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
