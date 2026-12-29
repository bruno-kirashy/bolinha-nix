//! Põe o ícone e a versão dentro do `Nix.exe`, sem precisar de nenhum programa a mais (`rc`, `windres`).
//! Só vale para o Windows; nos outros sistemas não faz nada.
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=recursos/nix.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let ico = std::fs::read("recursos/nix.ico").expect("falta recursos/nix.ico");
    let saida = Path::new(&std::env::var("OUT_DIR").unwrap()).join("recursos.o");
    std::fs::write(&saida, objeto(&recursos(&ico))).unwrap();
    println!("cargo:rustc-link-arg-bins={}", saida.display());
}

struct Recurso {
    tipo: u32,
    id: u32,
    dados: Vec<u8>,
}

/// Em ordem de tipo e de número, como o Windows exige.
fn recursos(ico: &[u8]) -> Vec<Recurso> {
    let u16_em = |i: usize| u16::from_le_bytes([ico[i], ico[i + 1]]) as usize;
    let u32_em = |i: usize| u32::from_le_bytes(ico[i..i + 4].try_into().unwrap()) as usize;
    let n = u16_em(4);
    let mut grupo = ico[..6].to_vec();
    let mut r = Vec::new();
    for i in 0..n {
        let e = 6 + 16 * i;
        let (tam, onde) = (u32_em(e + 8), u32_em(e + 12));
        r.push(Recurso {
            tipo: 3,
            id: i as u32 + 1,
            dados: ico[onde..onde + tam].to_vec(),
        });
        grupo.extend(&ico[e..e + 12]);
        grupo.extend((i as u16 + 1).to_le_bytes());
    }
    r.push(Recurso { tipo: 14, id: 1, dados: grupo });
    r.push(Recurso { tipo: 16, id: 1, dados: versao() });
    r
}

/// Um bloco da ficha de versão: nome, valor e o que vem dentro.
fn bloco(nome: &str, texto: bool, valor: &[u8], dentro: &[Vec<u8>]) -> Vec<u8> {
    let alinhar = |b: &mut Vec<u8>| b.resize(b.len().next_multiple_of(4), 0);
    let tam_valor = if texto { valor.len() / 2 } else { valor.len() } as u16;
    let mut b = vec![0, 0];
    b.extend(tam_valor.to_le_bytes());
    b.extend((texto as u16).to_le_bytes());
    b.extend(largo(nome));
    alinhar(&mut b);
    b.extend(valor);
    for d in dentro {
        alinhar(&mut b);
        b.extend(d);
    }
    let n = b.len() as u16;
    b[..2].copy_from_slice(&n.to_le_bytes());
    b
}
fn largo(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

fn versao() -> Vec<u8> {
    let v = std::env::var("CARGO_PKG_VERSION").unwrap();
    let parte = |p: &str| std::env::var(format!("CARGO_PKG_VERSION_{p}")).unwrap().parse::<u32>().unwrap();
    let (alto, baixo) = (parte("MAJOR") << 16 | parte("MINOR"), parte("PATCH") << 16);
    let fixo: Vec<u8> = [0xfeef04bd, 0x10000, alto, baixo, alto, baixo, 0x3f, 0, 0x40004, 1, 0, 0, 0]
        .iter()
        .flat_map(|n: &u32| n.to_le_bytes())
        .collect();
    let textos = [
        ("Comments", "Bolinha que reage à voz do app do Claude"),
        ("FileDescription", "Nix"),
        ("FileVersion", &v),
        ("InternalName", "Nix.exe"),
        ("LegalCopyright", "Licença MIT"),
        ("OriginalFilename", "Nix.exe"),
        ("ProductName", "Nix"),
        ("ProductVersion", &v),
    ];
    let textos: Vec<_> = textos.iter().map(|(n, t)| bloco(n, true, &largo(t), &[])).collect();
    let tabela = bloco("041604B0", true, &[], &textos); // português do Brasil, Unicode
    let idiomas = bloco("Translation", false, &[0x16, 0x04, 0xb0, 0x04], &[]);
    bloco(
        "VS_VERSION_INFO",
        false,
        &fixo,
        &[bloco("StringFileInfo", true, &[], &[tabela]), bloco("VarFileInfo", true, &[], &[idiomas])],
    )
}

/// Um arquivo objeto só com a parte `.rsrc`: a árvore tipo → número → idioma, a lista de dados e os dados.
fn objeto(rs: &[Recurso]) -> Vec<u8> {
    let mut tipos: Vec<u32> = rs.iter().map(|r| r.tipo).collect();
    tipos.dedup();
    let pasta = |filhos: usize| 16 + 8 * filhos;
    let nivel2 = pasta(tipos.len());
    let nivel3 = nivel2 + tipos.iter().map(|t| pasta(rs.iter().filter(|r| r.tipo == *t).count())).sum::<usize>();
    let lista = nivel3 + rs.len() * pasta(1);
    let dados = lista + rs.len() * 16;

    let mut s: Vec<u8> = Vec::new();
    let por = |s: &mut Vec<u8>, n: u32| s.extend(n.to_le_bytes());
    let cabeca = |s: &mut Vec<u8>, filhos: usize| {
        s.extend([0; 14]);
        s.extend((filhos as u16).to_le_bytes());
    };
    const PASTA: u32 = 1 << 31;
    cabeca(&mut s, tipos.len());
    let mut onde = nivel2;
    for t in &tipos {
        por(&mut s, *t);
        por(&mut s, onde as u32 | PASTA);
        onde += pasta(rs.iter().filter(|r| r.tipo == *t).count());
    }
    let mut i = 0;
    for t in &tipos {
        let destes: Vec<_> = rs.iter().filter(|r| r.tipo == *t).collect();
        cabeca(&mut s, destes.len());
        for r in destes {
            por(&mut s, r.id);
            por(&mut s, (nivel3 + i * pasta(1)) as u32 | PASTA);
            i += 1;
        }
    }
    for i in 0..rs.len() {
        cabeca(&mut s, 1);
        por(&mut s, 0x416);
        por(&mut s, (lista + i * 16) as u32);
    }
    let mut onde = dados;
    let mut acertos = Vec::new();
    for r in rs {
        acertos.push(s.len() as u32); // o ligador soma aqui o lugar final do `.rsrc`
        por(&mut s, onde as u32);
        por(&mut s, r.dados.len() as u32);
        s.extend([0; 8]);
        onde += r.dados.len().next_multiple_of(8);
    }
    for r in rs {
        s.extend(&r.dados);
        s.resize(s.len().next_multiple_of(8), 0);
    }

    let maquina: u16 = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => 0xaa64,
        Ok("x86") => 0x14c,
        _ => 0x8664,
    };
    let acerto: u16 = match maquina {
        0xaa64 => 2,
        0x14c => 7,
        _ => 3,
    };
    let (inicio, fim) = (60u32, 60 + s.len() as u32);
    let simbolos = fim + 10 * acertos.len() as u32;
    let mut o = Vec::new();
    o.extend(maquina.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    for n in [0, simbolos, 1, 0] {
        por(&mut o, n);
    }
    o.extend(b".rsrc\0\0\0");
    for n in [0, 0, s.len() as u32, inicio, fim, 0, acertos.len() as u32, 0x4030_0040] {
        por(&mut o, n);
    }
    o.extend(s);
    for a in acertos {
        por(&mut o, a);
        por(&mut o, 0);
        o.extend(acerto.to_le_bytes());
    }
    o.extend(b".rsrc\0\0\0");
    por(&mut o, 0);
    o.extend([1, 0, 0, 0, 3, 0]); // na primeira parte, sem tipo, símbolo só deste arquivo
    por(&mut o, 4); // sem nomes compridos
    o
}
