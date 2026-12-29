//! "Verificar atualizações": é o único momento em que a Nix usa a internet, e só quando a pessoa clica.
//! Pergunta ao GitHub quais versões existem, baixa o arquivo, confere se chegou inteiro e troca.
//!
//! Cada Nix só enxerga as próprias versões: a marca diz a linguagem (`rust-v1.0.0`; a em C# usa outra) e o arquivo diz o
//! sistema. Uma versão sem o arquivo deste sistema é como se não existisse.
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tinyjson::JsonValue;

/// Baixa um endereço `https`. Cada sistema tem a sua.
pub type Baixar = fn(&str) -> Result<Vec<u8>, String>;
pub type Numero = [u32; 3];

const LISTA: &str = "https://api.github.com/repos/bruno-kirashy/bolinha-nix/releases?per_page=100";
const ARQUIVOS: &str = "https://github.com/bruno-kirashy/bolinha-nix/releases/download";
pub const PAGINA: &str = "https://github.com/bruno-kirashy/bolinha-nix/releases";
const MARCA: &str = "rust-v";

#[derive(Clone, Debug, PartialEq)]
pub struct Nova {
    pub numero: Numero,
    marca: String,
    sha256: String,
}

pub fn numero(s: &str) -> Option<Numero> {
    let mut p = s.split('.').map(|n| n.parse().ok());
    let r = [p.next()??, p.next()??, p.next()??];
    p.next().is_none().then_some(r)
}
pub fn escrever(n: Numero) -> String {
    format!("{}.{}.{}", n[0], n[1], n[2])
}
/// A versão deste programa, escrita em `Cargo.toml`.
pub fn atual() -> Numero {
    numero(env!("CARGO_PKG_VERSION").split('-').next().unwrap_or("")).unwrap_or_default()
}

/// A maior versão publicada que tem o `arquivo` deste sistema.
fn escolher(resposta: &[u8], arquivo: &str) -> Result<Option<Nova>, String> {
    let estranha = || "A resposta do GitHub veio diferente do esperado.".to_string();
    let j: JsonValue = std::str::from_utf8(resposta).ok().and_then(|t| t.parse().ok()).ok_or_else(estranha)?;
    let lista: &Vec<JsonValue> = j.get().ok_or_else(estranha)?;
    let versao = |v: &JsonValue| -> Option<Nova> {
        let o: &std::collections::HashMap<String, JsonValue> = v.get()?;
        let sim = |campo: &str| o.get(campo).and_then(|b| b.get::<bool>()).copied().unwrap_or(false);
        if sim("draft") || sim("prerelease") {
            return None;
        }
        let marca: &String = o.get("tag_name")?.get()?;
        let numero = numero(marca.strip_prefix(MARCA)?)?;
        let anexos: &Vec<JsonValue> = o.get("assets")?.get()?;
        let sha256 = anexos.iter().find_map(|a| {
            let a: &std::collections::HashMap<String, JsonValue> = a.get()?;
            (a.get("name")?.get::<String>()? == arquivo).then_some(())?;
            Some(a.get("digest")?.get::<String>()?.strip_prefix("sha256:")?.to_lowercase())
        })?;
        Some(Nova {
            numero,
            marca: marca.clone(),
            sha256,
        })
    };
    Ok(lista.iter().filter_map(versao).max_by_key(|v| v.numero))
}

/// Devolve a versão nova, ou nada se esta já é a mais nova.
pub fn procurar(baixar: Baixar, arquivo: &str) -> Result<Option<Nova>, String> {
    Ok(escolher(&baixar(LISTA)?, arquivo)?.filter(|v| v.numero > atual()))
}

fn ao_lado(programa: &Path, fim: &str) -> PathBuf {
    let mut p = programa.as_os_str().to_owned();
    p.push(fim);
    p.into()
}
/// Nomes para o programa antigo. São três porque um deles pode ser o próprio programa que está aberto.
fn antigos(programa: &Path) -> [PathBuf; 3] {
    [".antigo", ".antigo2", ".antigo3"].map(|f| ao_lado(programa, f))
}

/// Baixa e troca. O sistema deixa mudar o nome de um programa aberto: o antigo sai da frente e o novo entra no lugar.
pub fn trocar(baixar: Baixar, v: &Nova, arquivo: &str, programa: &Path) -> Result<(), String> {
    let dados = baixar(&format!("{ARQUIVOS}/{}/{arquivo}", v.marca))?;
    let soma: String = Sha256::digest(&dados).iter().map(|b| format!("{b:02x}")).collect();
    if soma != v.sha256 {
        return Err("O arquivo baixado chegou diferente do original.".into());
    }
    let novo = ao_lado(programa, ".novo");
    let por = || -> std::io::Result<()> {
        std::fs::write(&novo, &dados)?;
        std::fs::set_permissions(&novo, std::fs::metadata(programa)?.permissions())?;
        let livres = antigos(programa);
        let antigo = livres.iter().find(|a| std::fs::remove_file(a).is_ok() || !a.exists()).unwrap_or(&livres[0]);
        std::fs::rename(programa, antigo)?;
        std::fs::rename(&novo, programa).inspect_err(|_| drop(std::fs::rename(antigo, programa)))
    };
    let r = por().map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&novo);
    r
}

/// Ao abrir: apaga o programa antigo que ficou da última atualização. Ele pode ainda estar terminando de fechar.
pub fn limpar(programa: &Path) {
    for _ in 0..20 {
        let sobrou = antigos(programa).iter().filter(|a| std::fs::remove_file(a).is_err() && a.exists()).count();
        if sobrou == 0 {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn versao(marca: &str, arquivo: &str, sha: &str, mais: &str) -> String {
        format!(
            r#"{{"tag_name":"{marca}","body":"texto com \"tag_name\": \"rust-v99.0.0\" ã"{mais},"assets":[{{"name":"outro.txt","digest":"sha256:00"}},{{"name":"{arquivo}","digest":"sha256:{sha}"}}]}}"#
        )
    }

    #[test]
    fn cada_nix_so_enxerga_as_proprias_versoes() {
        let lista = format!(
            "[{},{},{},{},{},{},{}]",
            versao("csharp-v9.0.0", "Nix.exe", "aa", ""),
            versao("v1.5.2", "Nix.exe", "bb", ""),
            versao("rust-v1.9.0", "Nix.exe", "cc", ""),
            versao("rust-v1.10.0", "Nix.exe", "DD", ""),
            versao("rust-v2.0.0", "nix-linux", "ee", ""),
            versao("rust-v3.0.0", "Nix.exe", "ff", r#","prerelease":true"#),
            versao("rust-v4.0", "Nix.exe", "ff", ""),
        );
        let w = escolher(lista.as_bytes(), "Nix.exe").unwrap().unwrap();
        assert_eq!((w.numero, w.marca.as_str(), w.sha256.as_str()), ([1, 10, 0], "rust-v1.10.0", "dd"));
        let l = escolher(lista.as_bytes(), "nix-linux").unwrap().unwrap();
        assert_eq!(l.numero, [2, 0, 0]);
        assert_eq!(escolher(b"[]", "Nix.exe"), Ok(None));
        for ruim in ["", "{}", "<html>", "[1,2", r#"{"message":"rate limit"}"#] {
            assert!(escolher(ruim.as_bytes(), "Nix.exe").is_err(), "{ruim}");
        }
        assert_eq!(escolher(b"[1,{},{\"tag_name\":7}]", "Nix.exe"), Ok(None));
    }

    #[test]
    fn troca_o_arquivo_e_recusa_o_estragado() {
        let pasta = std::env::temp_dir().join(format!("nix-troca-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let programa = pasta.join("Nix.exe");
        std::fs::write(&programa, "velho").unwrap();
        let mut v = Nova {
            numero: [9, 0, 0],
            marca: "rust-v9.0.0".into(),
            sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(), // de "abc"
        };
        let baixar: Baixar = |url| {
            assert_eq!(url, "https://github.com/bruno-kirashy/bolinha-nix/releases/download/rust-v9.0.0/Nix.exe");
            Ok(b"abc".to_vec())
        };
        assert!(trocar(|_| Err("sem internet".into()), &v, "Nix.exe", &programa).is_err());
        assert!(trocar(|_| Ok(b"abd".to_vec()), &v, "Nix.exe", &programa).is_err());
        assert_eq!(std::fs::read(&programa).unwrap(), b"velho");
        trocar(baixar, &v, "Nix.exe", &programa).unwrap();
        assert_eq!(std::fs::read(&programa).unwrap(), b"abc");
        assert_eq!(std::fs::read(pasta.join("Nix.exe.antigo")).unwrap(), b"velho");
        limpar(&programa);
        assert_eq!(std::fs::read_dir(&pasta).unwrap().count(), 1);
        v.sha256.clear();
        assert!(trocar(baixar, &v, "Nix.exe", &programa).is_err());
    }

    /// Com o programa de verdade aberto. `NIX_EXE`: uma cópia dele, numa pasta de teste.
    #[test]
    #[ignore = "abre o programa"]
    fn troca_com_ela_aberta() {
        let programa = PathBuf::from(std::env::var("NIX_EXE").unwrap());
        let dados = std::fs::read(&programa).unwrap();
        let soma: String = Sha256::digest(&dados).iter().map(|b| format!("{b:02x}")).collect();
        let v = Nova {
            numero: [9, 0, 0],
            marca: "rust-v9.0.0".into(),
            sha256: soma,
        };
        let abrir = |op: &str| std::process::Command::new(&programa).args(["--demo", op]).spawn().unwrap();
        let espera = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
        let mut velha = abrir("--guia");
        espera(1000);
        let baixar: Baixar = |_| Ok(std::fs::read(std::env::var("NIX_EXE").unwrap()).unwrap());
        trocar(baixar, &v, "Nix.exe", &programa).unwrap();
        let antigo = ao_lado(&programa, ".antigo");
        assert!(antigo.exists() && programa.exists());
        let mut nova = abrir("--atualizada");
        espera(1500);
        assert!(nova.try_wait().unwrap().is_none(), "a nova não esperou a antiga fechar");
        velha.kill().unwrap();
        velha.wait().unwrap();
        espera(2500);
        let viva = nova.try_wait().unwrap().is_none();
        let _ = nova.kill();
        assert!(viva && !antigo.exists());
    }

    #[test]
    fn numeros() {
        assert_eq!(numero("1.10.3"), Some([1, 10, 3]));
        for ruim in ["1.2", "1.2.3.4", "1.a.3", "", "-1.0.0"] {
            assert_eq!(numero(ruim), None, "{ruim}");
        }
        assert!(atual() > [0, 0, 0]);
    }
}
