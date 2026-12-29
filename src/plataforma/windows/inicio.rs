//! Liga e desliga a abertura junto com o Windows, só para o usuário atual e só quando a pessoa escolhe.
//! Aparece também no Gerenciador de Tarefas, em "Aplicativos de inicialização". É o mesmo lugar usado pela versão em C#.
use std::path::Path;
use windows::Win32::System::Registry::*;
use windows::core::{HSTRING, PCWSTR, w};

const LUGAR: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");

fn comando(programa: &Path) -> String {
    format!("\"{}\" --escondida", programa.display())
}

pub fn ligado(nome: &str, programa: &Path) -> bool {
    let mut texto = [0u16; 1024];
    let mut bytes = size_of_val(&texto) as u32;
    // SAFETY: `bytes` diz o espaço que há em `texto`.
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            LUGAR,
            &HSTRING::from(nome),
            RRF_RT_REG_SZ,
            None,
            Some(texto.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    let n = (bytes as usize / 2).saturating_sub(1);
    r.is_ok() && String::from_utf16_lossy(&texto[..n]).to_lowercase() == comando(programa).to_lowercase()
}

pub fn mudar(nome: &str, programa: &Path, ligar: bool) {
    let nome = HSTRING::from(nome);
    // SAFETY: o texto termina em zero e o tamanho está em bytes.
    let _ = unsafe {
        if ligar {
            let c: Vec<u16> = comando(programa).encode_utf16().chain([0]).collect();
            RegSetKeyValueW(HKEY_CURRENT_USER, LUGAR, &nome, REG_SZ.0, Some(c.as_ptr().cast()), c.len() as u32 * 2)
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, LUGAR, &nome)
        }
    };
}
