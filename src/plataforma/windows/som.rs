//! Pergunta ao Windows quais programas usam o alto-falante e o microfone e lê o VOLUME só do app do Claude.
//! Conversa por voz = o app do Claude com o microfone E o alto-falante abertos ao mesmo tempo. Nenhum áudio é lido.
use crate::nucleo::som::Som;
use std::collections::HashMap;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::*;
use windows::core::{Interface, PWSTR, Result};

const ENTRE_PROCURAS: Duration = Duration::from_secs(1);
/// Uma falha rápida não faz a bolinha sumir.
const TOLERANCIA: Duration = Duration::from_secs(3);

pub fn ouvir(som: &'static Som) {
    let _ = std::thread::Builder::new().name("som".into()).stack_size(256 * 1024).spawn(move || {
        // SAFETY: esta linha de execução só usa COM daqui para baixo.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        Ouvinte::default().rodar(som);
    });
}

#[derive(Default)]
struct Ouvinte {
    medidores: Vec<IAudioMeterInformation>,
    eh_claude: HashMap<u32, bool>,
}

impl Ouvinte {
    fn rodar(&mut self, som: &Som) {
        let mut proxima = Instant::now();
        let mut visto: Option<Instant> = None;
        loop {
            if Instant::now() >= proxima {
                self.medidores.clear();
                // Aparelho de som trocado no meio: conta como fechado e tenta de novo na próxima.
                let (microfone, saida) = self.procurar(som).unwrap_or_default();
                if !saida {
                    som.saida_fechou.store(true, Relaxed);
                }
                if microfone && saida {
                    visto = Some(Instant::now());
                }
                som.conversando.store(visto.is_some_and(|v| v.elapsed() < TOLERANCIA), Relaxed);
                proxima = Instant::now() + ENTRE_PROCURAS;
            }
            let medir = som.conversando() && som.atenta.load(Relaxed);
            // SAFETY: os medidores são desta linha de execução.
            let pico = if medir {
                self.medidores.iter().filter_map(|m| unsafe { m.GetPeakValue() }.ok()).fold(0.0, f32::max)
            } else {
                0.0
            };
            som.guardar_pico(pico);
            std::thread::sleep(if medir { Duration::from_millis(15) } else { ENTRE_PROCURAS });
        }
    }

    fn procurar(&mut self, som: &Som) -> Result<(bool, bool)> {
        // SAFETY: COM já foi iniciado nesta linha.
        let lista: IMMDeviceEnumerator = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? };
        // Sem o microfone aberto não há conversa: nem olha os alto-falantes (a parte mais demorada),
        // a não ser para notar que a chamada anterior terminou.
        let microfone = self.sessoes(&lista, eCapture)?;
        let saida = if microfone || !som.saida_fechou.load(Relaxed) {
            self.sessoes(&lista, eRender)?
        } else {
            false
        };
        Ok((microfone, saida))
    }

    /// Diz se o app do Claude tem algum aparelho deste tipo aberto; nos alto-falantes, guarda os medidores de volume.
    fn sessoes(&mut self, lista: &IMMDeviceEnumerator, fluxo: EDataFlow) -> Result<bool> {
        let mut aberta = false;
        // SAFETY: só perguntas ao Windows, com os objetos que ele mesmo devolveu.
        unsafe {
            let aparelhos = lista.EnumAudioEndpoints(fluxo, DEVICE_STATE_ACTIVE)?;
            for i in 0..aparelhos.GetCount()? {
                // Um aparelho com problema não impede de olhar os outros.
                let Ok(ses) = aparelhos
                    .Item(i)
                    .and_then(|a| a.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None))
                    .and_then(|g| g.GetSessionEnumerator())
                else {
                    continue;
                };
                for j in 0..ses.GetCount().unwrap_or(0) {
                    let Ok(c) = ses.GetSession(j).and_then(|s| s.cast::<IAudioSessionControl2>()) else {
                        continue;
                    };
                    let pid = c.GetProcessId().unwrap_or(0);
                    if pid == 0 || c.GetState() != Ok(AudioSessionStateActive) || !self.do_claude(pid) {
                        continue;
                    }
                    aberta = true;
                    if fluxo == eRender {
                        self.medidores.extend(c.cast::<IAudioMeterInformation>());
                    }
                }
            }
        }
        Ok(aberta)
    }

    fn do_claude(&mut self, pid: u32) -> bool {
        if self.eh_claude.len() > 200 {
            self.eh_claude.clear();
        }
        *self.eh_claude.entry(pid).or_insert_with(|| caminho(pid).is_some_and(|c| eh_app_do_claude(&c)))
    }
}

/// O app do computador; a pasta "claude-code" é a ferramenta de linha de comando, que não fala.
fn eh_app_do_claude(caminho: &str) -> bool {
    let c = caminho.to_lowercase();
    c.ends_with("\\claude.exe") && !c.contains("\\claude-code\\")
}

fn caminho(pid: u32) -> Option<String> {
    let mut nome = [0u16; 1024];
    let mut n = nome.len() as u32;
    // SAFETY: `n` diz o espaço que existe em `nome`.
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(nome.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        r.ok()?;
    }
    Some(String::from_utf16_lossy(&nome[..n as usize]))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Para olhar durante uma conversa por voz: `cargo test ouvir_de_verdade -- --ignored --nocapture`
    #[test]
    #[ignore = "precisa de uma conversa por voz aberta no app do Claude"]
    fn ouvir_de_verdade() {
        static SOM: Som = Som::novo();
        SOM.atenta.store(true, Relaxed);
        ouvir(&SOM);
        let mut maior = 0.0f32;
        for i in 1..=600 {
            std::thread::sleep(Duration::from_millis(20));
            maior = maior.max(SOM.pico());
            if i % 50 == 0 {
                println!("{} s: conversando={} maior volume={maior:.4}", i / 50, SOM.conversando());
                maior = 0.0;
            }
        }
    }

    #[test]
    fn so_o_app_do_claude() {
        assert!(eh_app_do_claude(r"C:\Program Files\WindowsApps\Claude_1.0\app\Claude.exe"));
        assert!(!eh_app_do_claude(r"C:\Users\a\AppData\Roaming\Claude\claude-code\2.0\claude.exe"));
        assert!(!eh_app_do_claude(r"C:\jogos\naoclaude.exe"));
        assert!(!eh_app_do_claude(r"C:\Program Files\Google\Chrome\chrome.exe"));
    }
}
