//! A Nix no Windows: abre uma vez só, cria a janela da bolinha e entrega cliques e tempo para a `App`.
mod bandeja;
mod camada;
mod fala;
mod inicio;
mod internet;
mod menu;
mod som;
mod telinha;

use crate::nucleo::app::{Acao, App, Opcoes};
use crate::nucleo::atualizar::{self, Baixar};
use crate::nucleo::imagem::Imagem;
use crate::nucleo::sistema::{Camada, Peso, Seta, Sistema, Tela};
use crate::nucleo::som::Som;
use crate::nucleo::voz::{Narrar, Wav};
use bandeja::Bandeja;
use camada::Janelinha;
use std::cell::RefCell;
use std::ops::Range;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use telinha::JanelaDaTelinha;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

static SOM: Som = Som::novo();
const ANIMAR: usize = 1;

pub struct Win {
    bolinha: Janelinha,
    sombra: Janelinha,
    gotas: Vec<Option<Janelinha>>,
    ritmo: u32,
    seta: Seta,
    bandeja: Bandeja,
    telinha: Option<JanelaDaTelinha>,
    programa: PathBuf,
    /// O nome dela na lista do que abre junto com o Windows.
    inicio: &'static str,
    /// O Windows toca direto da memória: o som precisa ficar guardado até acabar.
    tocando: Wav,
}

struct Nix {
    app: App,
    win: Win,
    tempo: Instant,
    /// Outra Nix foi aberta e pediu para esta aparecer.
    chamar: HANDLE,
}

thread_local! { static NIX: RefCell<Option<Nix>> = const { RefCell::new(None) }; }

/// Usa a Nix, se ela não estiver no meio de outra coisa. Alguns avisos do Windows chegam de dentro das nossas próprias chamadas.
fn com<R>(f: impl FnOnce(&mut Nix, f64) -> R) -> Option<R> {
    NIX.with(|n| {
        let mut n = n.try_borrow_mut().ok()?;
        let n = n.as_mut()?;
        let agora = n.tempo.elapsed().as_secs_f64();
        Some(f(n, agora))
    })
}

pub fn rodar(op: Opcoes) {
    let fim = match (op.teste, op.demo) {
        (true, _) => ".teste",
        (_, true) => ".demo",
        _ => "",
    };
    let nome = |s: &str| HSTRING::from(format!("{s}{fim}"));
    // SAFETY: chamadas comuns do Windows, todas nesta mesma linha de execução.
    unsafe {
        // Os mesmos nomes da versão em C#: as duas nunca ficam abertas ao mesmo tempo.
        let abrir = || {
            let m = CreateMutexW(None, true, &nome("Nix.Bolinha"));
            (GetLastError() == ERROR_ALREADY_EXISTS, m)
        };
        let (mut ja_aberta, mut unica) = abrir();
        // Depois de uma atualização, a antiga leva um instante para fechar.
        for _ in 0..if op.atualizada { 150 } else { 0 } {
            if !ja_aberta {
                break;
            }
            if let Ok(m) = unica {
                let _ = CloseHandle(m);
            }
            std::thread::sleep(Duration::from_millis(100));
            (ja_aberta, unica) = abrir();
        }
        let Ok(chamar) = CreateEventW(None, false, false, &nome("Nix.Bolinha.chamar")) else {
            return;
        };
        if ja_aberta {
            if !op.escondida {
                let _ = SetEvent(chamar);
            }
            return;
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        camada::registrar(Some(janela));
        telinha::registrar();
        let programa = std::env::current_exe().unwrap_or_default();
        let este = programa.clone();
        std::thread::spawn(move || atualizar::limpar(&este));
        let bolinha = Janelinha::nova(true);
        let mut win = Win {
            bandeja: Bandeja::nova(bolinha.hwnd),
            bolinha,
            sombra: Janelinha::nova(false),
            gotas: Vec::new(),
            ritmo: 0,
            seta: Seta::Normal,
            telinha: None,
            programa,
            inicio: if op.teste || op.demo { "NixTeste" } else { "Nix" },
            tocando: Wav::default(),
        };
        if !op.demo {
            som::ouvir(&SOM);
        }
        let app = App::nova(&op, &SOM, &mut win);
        win.pintar_icone(app.ajustes.cor);
        win.bandeja.repor();
        NIX.with(|n| {
            *n.borrow_mut() = Some(Nix {
                app,
                win,
                tempo: Instant::now(),
                chamar,
            })
        });
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        drop(NIX.take()); // fecha as janelas antes de o programa terminar
    }
}

extern "system" fn janela(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if w.0 == ANIMAR => {
            com(|n, agora| {
                // SAFETY: o evento vive enquanto o programa estiver aberto.
                if unsafe { WaitForSingleObject(n.chamar, 0) } == WAIT_OBJECT_0 {
                    n.app.chamar(&mut n.win);
                }
                n.app.quadro(agora, &mut n.win);
            });
        }
        WM_TIMER => menu::redesenhar(),
        WM_LBUTTONDOWN => drop(com(|n, agora| n.app.apertar(agora, &mut n.win))),
        WM_LBUTTONUP | WM_CAPTURECHANGED => drop(com(|n, _| n.app.soltar(&mut n.win))),
        WM_MOUSEMOVE => drop(com(|n, _| n.app.mover(&mut n.win))),
        WM_MOUSEWHEEL => drop(com(|n, _| n.app.roda((w.0 >> 16) as i16 > 0, &mut n.win))),
        WM_RBUTTONUP => abrir_menu(h),
        bandeja::AVISO => match l.0 as u32 & 0xffff {
            WM_LBUTTONUP => drop(com(|n, agora| n.app.alternar(agora, &mut n.win))),
            WM_RBUTTONUP => abrir_menu(h),
            _ => {}
        },
        WM_SETCURSOR => return LRESULT(1),                          // a seta é escolhida em `Sistema::seta`
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize), // clicar nela não tira o foco do outro programa
        WM_DESTROY => {
            // A sombra e as gotas também passam por aqui; só a bolinha fecha o programa.
            if com(|n, _| (n.win.bolinha.hwnd == h).then(|| n.win.bandeja.tirar())).flatten().is_some() {
                // SAFETY: encerra o laço de mensagens desta linha.
                unsafe { PostQuitMessage(0) };
            }
        }
        _ if msg == bandeja::barra_recriada() => drop(com(|n, _| n.win.bandeja.repor())),
        // SAFETY: repassa ao Windows o que não é nosso.
        _ => return unsafe { DefWindowProcW(h, msg, w, l) },
    }
    LRESULT(0)
}

fn abrir_menu(h: HWND) {
    let Some(opcoes) = com(|n, agora| {
        n.app.menu_aberto = true;
        n.app.menu(agora)
    }) else {
        return;
    };
    // Aqui a Nix não está em uso: a animação continua enquanto o menu está aberto.
    let escolha = menu::abrir(h, &opcoes);
    com(|n, agora| {
        n.app.menu_aberto = false;
        match escolha {
            Some(Acao::Alternar) => n.app.alternar(agora, &mut n.win),
            Some(Acao::Trancar) => n.app.trancar(agora, &mut n.win),
            Some(Acao::Menu) => n.app.abrir_menu(agora, &mut n.win),
            Some(Acao::Fechar) | None => {}
        }
    });
    if escolha == Some(Acao::Fechar) {
        // SAFETY: é a nossa janela, e a Nix não está em uso neste ponto.
        unsafe { drop(DestroyWindow(h)) };
    }
}

fn monitor(x: i32, y: i32) -> MONITORINFO {
    let mut i = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: só preenche a estrutura, com o tamanho certo.
    let _ = unsafe { GetMonitorInfoW(MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST), &mut i) };
    i
}
fn tela(r: RECT) -> Tela {
    Tela {
        x: r.left,
        y: r.top,
        l: r.right - r.left,
        a: r.bottom - r.top,
    }
}

impl Sistema for Win {
    fn mouse(&self) -> (i32, i32) {
        let mut p = POINT::default();
        // SAFETY: só preenche o ponto.
        let _ = unsafe { GetCursorPos(&mut p) };
        (p.x, p.y)
    }

    fn tela_de(&self, x: i32, y: i32) -> Tela {
        tela(monitor(x, y).rcMonitor)
    }

    fn escala(&self) -> f32 {
        // SAFETY: a janela existe enquanto a Nix existir.
        unsafe { GetDpiForWindow(self.bolinha.hwnd) as f32 / 96.0 }
    }

    fn mostrar(&mut self, c: Camada, img: &Imagem, x: i32, y: i32, opacidade: f32) {
        let atras_de = self.bolinha.hwnd;
        match c {
            Camada::Bolinha => self.bolinha.mostrar(img, x, y, opacidade, None),
            Camada::Sombra => self.sombra.mostrar(img, x, y, opacidade, Some(atras_de)),
            Camada::Gota(i) => {
                if self.gotas.len() <= i {
                    self.gotas.resize_with(i + 1, || None);
                }
                self.gotas[i].get_or_insert_with(|| Janelinha::nova(false)).mostrar(img, x, y, opacidade, Some(atras_de));
            }
        }
    }

    fn esconder(&mut self, c: Camada) {
        match c {
            Camada::Bolinha => self.bolinha.esconder(),
            Camada::Sombra => self.sombra.esconder(),
            Camada::Gota(i) => drop(self.gotas.get_mut(i).and_then(Option::take)),
        }
    }

    fn para_frente(&mut self) {
        self.bolinha.por(HWND_TOPMOST);
        self.sombra.por(self.bolinha.hwnd);
    }

    fn segurar_mouse(&mut self, sim: bool) {
        // SAFETY: a janela é desta linha de execução.
        unsafe {
            if sim {
                SetCapture(self.bolinha.hwnd);
            } else {
                let _ = ReleaseCapture();
            }
        }
    }

    fn seta(&mut self, s: Seta) {
        self.seta = s;
        let qual = match s {
            Seta::Normal => IDC_ARROW,
            Seta::Mao => IDC_HAND,
            Seta::Mover => IDC_SIZEALL,
        };
        // SAFETY: setas que vêm com o Windows; não precisam ser liberadas.
        unsafe {
            if let Ok(c) = LoadCursorW(None, qual) {
                SetCursor(c);
            }
        }
    }

    fn ritmo(&mut self, ms: u32) {
        if ms != self.ritmo {
            self.ritmo = ms;
            // SAFETY: troca o tempo do mesmo relógio.
            unsafe { SetTimer(self.bolinha.hwnd, ANIMAR, ms, None) };
        }
    }

    fn tocar(&mut self, wav: Wav) {
        // SAFETY: o som anterior para antes de ser solto, e o novo fica guardado em `tocando` até o próximo.
        unsafe {
            let _ = PlaySoundW(None, None, SND_NODEFAULT);
            self.tocando = wav;
            let _ = PlaySoundW(PCWSTR(self.tocando.as_ptr().cast()), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
        }
    }

    fn fonte(&self, peso: Peso) -> Option<Vec<u8>> {
        let nome = match peso {
            Peso::Normal => "segoeui.ttf",
            Peso::Medio => "seguisb.ttf",
            Peso::Negrito => "segoeuib.ttf",
        };
        let windows = std::env::var_os("WINDIR").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
        std::fs::read(windows.join("Fonts").join(nome)).ok()
    }

    fn pasta(&self) -> PathBuf {
        self.programa.parent().map(Into::into).unwrap_or_default()
    }

    fn descansar(&mut self) {
        // SAFETY: pede ao Windows para recolher a memória que não está em uso.
        let _ = unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
    }

    fn area_livre(&self, x: i32, y: i32) -> (Tela, f32) {
        let (mut dx, mut dy) = (96, 96);
        // SAFETY: só preenche os números.
        let _ = unsafe { GetDpiForMonitor(MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST), MDT_EFFECTIVE_DPI, &mut dx, &mut dy) };
        (tela(monitor(x, y).rcWork), dx as f32 / 96.0)
    }
    fn telinha_abrir(&mut self, titulo: &str, lugar: Tela) {
        self.telinha = Some(JanelaDaTelinha::nova(titulo, lugar, self.bandeja.icone()));
    }
    fn telinha_desenhar(&mut self, img: &Imagem, linhas: Range<usize>) {
        if let Some(t) = &mut self.telinha {
            t.desenhar(img, linhas);
        }
    }
    fn telinha_mover(&mut self, x: i32, y: i32) {
        if let Some(t) = &self.telinha {
            t.mover(x, y);
        }
    }
    fn telinha_focar(&mut self) {
        if let Some(t) = &self.telinha {
            t.focar();
        }
    }
    fn telinha_fechar(&mut self) {
        self.telinha = None;
    }

    fn nome(&self) -> &'static str {
        "Windows"
    }
    fn com_sistema(&self) -> bool {
        inicio::ligado(self.inicio, &self.programa)
    }
    fn mudar_com_sistema(&mut self, ligar: bool) {
        inicio::mudar(self.inicio, &self.programa, ligar);
    }
    fn pintar_icone(&mut self, cor: usize) {
        if let Some(antigo) = self.bandeja.pintar(cor) {
            if let Some(t) = &self.telinha {
                t.pintar(self.bandeja.icone());
            }
            // SAFETY: ninguém mais usa o ícone antigo.
            let _ = unsafe { DestroyIcon(antigo) };
        }
    }
    fn narrador(&self) -> Narrar {
        fala::narrar
    }
    fn internet(&self) -> Baixar {
        internet::baixar
    }
    fn arquivo(&self) -> &'static str {
        "Nix.exe"
    }
    fn programa(&self) -> PathBuf {
        self.programa.clone()
    }
    fn abrir_pagina(&mut self, endereco: &str) {
        // SAFETY: abre o endereço no navegador da pessoa.
        unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(endereco), None, None, SW_SHOWNORMAL) };
    }
    fn reabrir(&mut self) {
        let _ = std::process::Command::new(&self.programa).arg("--atualizada").spawn();
        // SAFETY: pede à nossa janela para fechar, depois que este quadro terminar.
        let _ = unsafe { PostMessageW(self.bolinha.hwnd, WM_CLOSE, None, None) };
    }
}
