//! Baixa um endereço `https` com o próprio Windows. Só é usada quando a pessoa clica em "Verificar atualizações".
use std::ffi::c_void;
use windows::Win32::Networking::WinHttp::*;
use windows::core::{HSTRING, PCWSTR, w};

const LIMITE: usize = 64 << 20;

struct Aberto(*mut c_void);
impl Drop for Aberto {
    fn drop(&mut self) {
        // SAFETY: fecha o que foi aberto.
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}
fn aberto(h: *mut c_void) -> Result<Aberto, String> {
    if h.is_null() {
        Err(windows::core::Error::from_win32().message())
    } else {
        Ok(Aberto(h))
    }
}

pub fn baixar(endereco: &str) -> Result<Vec<u8>, String> {
    let (casa, caminho) = endereco.strip_prefix("https://").and_then(|e| e.split_once('/')).ok_or("Endereço estranho.")?;
    let erro = |e: windows::core::Error| e.message();
    // SAFETY: cada peça fica aberta até o fim da função, e os tamanhos passados são os dos espaços usados.
    unsafe {
        let s = aberto(WinHttpOpen(w!("Nix"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
        WinHttpSetTimeouts(s.0, 20000, 20000, 20000, 20000).map_err(erro)?;
        let c = aberto(WinHttpConnect(s.0, &HSTRING::from(casa), 443, 0))?;
        let r = aberto(WinHttpOpenRequest(
            c.0,
            w!("GET"),
            &HSTRING::from(format!("/{caminho}")),
            None,
            None,
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        WinHttpSendRequest(r.0, None, None, 0, 0, 0).map_err(erro)?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).map_err(erro)?;
        let (mut estado, mut n) = (0u32, 4u32);
        WinHttpQueryHeaders(
            r.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut estado).cast()),
            &mut n,
            std::ptr::null_mut(),
        )
        .map_err(erro)?;
        if estado != 200 {
            return Err(format!("O GitHub respondeu com o erro {estado}."));
        }
        let (mut tudo, mut parte) = (Vec::new(), vec![0u8; 64 << 10]);
        loop {
            let mut lidos = 0;
            WinHttpReadData(r.0, parte.as_mut_ptr().cast(), parte.len() as u32, &mut lidos).map_err(erro)?;
            if lidos == 0 {
                return Ok(tudo);
            }
            tudo.extend_from_slice(&parte[..lidos as usize]);
            if tudo.len() > LIMITE {
                return Err("O arquivo é grande demais.".into());
            }
        }
    }
}

#[cfg(test)]
mod testes {
    /// `cargo test internet_de_verdade -- --ignored`
    #[test]
    #[ignore = "usa a internet"]
    fn internet_de_verdade() {
        use crate::nucleo::atualizar::{escrever, procurar};
        let t = std::time::Instant::now();
        println!(
            "no GitHub: {:?}, {:.1?}",
            procurar(super::baixar, "Nix.exe").unwrap().map(|v| escrever(v.numero)),
            t.elapsed()
        );
        let exe = super::baixar("https://github.com/bruno-kirashy/bolinha-nix/releases/download/v1.5.2/Nix.exe").unwrap();
        assert_eq!((exe.len(), &exe[..2]), (712704, &b"MZ"[..]));
        println!("arquivo: {:.1?}", t.elapsed());
        assert!(super::baixar("https://github.com/bruno-kirashy/bolinha-nix/releases/download/nada/Nix.exe").is_err());
        println!("erro 404: {:.1?}", t.elapsed());
        assert!(super::baixar("https://nao-existe.invalid/x").is_err());
        println!("site que não existe: {:.1?}", t.elapsed());
    }
}
