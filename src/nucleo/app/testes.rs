//! Usa a Nix inteira num computador de mentira: o mesmo teste vale no Windows e no Linux.
use super::*;
use crate::nucleo::atualizar::Baixar;
use crate::nucleo::sistema::Tela;
use crate::nucleo::telinha::Tecla;
use crate::nucleo::voz::{Narrar, Wav};
use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;

struct Falso {
    mouse: (i32, i32),
    camadas: HashMap<String, (i32, i32, f32)>,
    ritmo: u32,
    tocou: usize,
    seguro: bool,
    pasta: PathBuf,
    telinha: Option<(String, Tela)>,
    linhas: usize,
    com_sistema: bool,
    icone: Option<usize>,
    paginas: usize,
    reabriu: usize,
    baixar: Baixar,
}

impl Falso {
    fn novo(nome: &str) -> Self {
        let pasta = std::env::temp_dir().join(format!("nix-teste-{}-{nome}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        Self {
            mouse: (5, 900),
            camadas: HashMap::new(),
            ritmo: 0,
            tocou: 0,
            seguro: false,
            pasta,
            telinha: None,
            linhas: 0,
            com_sistema: false,
            icone: None,
            paginas: 0,
            reabriu: 0,
            baixar: |_| Err("sem internet".into()),
        }
    }
    fn tem(&self, c: Camada) -> bool {
        self.camadas.contains_key(&format!("{c:?}"))
    }
}

impl Sistema for Falso {
    fn mouse(&self) -> (i32, i32) {
        self.mouse
    }
    fn tela_de(&self, _: i32, _: i32) -> Tela {
        Tela { x: 0, y: 0, l: 1920, a: 1080 }
    }
    fn escala(&self) -> f32 {
        1.0
    }
    fn mostrar(&mut self, c: Camada, img: &Imagem, x: i32, y: i32, opacidade: f32) {
        assert_eq!(img.pontos.len(), img.larg * img.alt);
        for p in &img.pontos {
            let a = p >> 24;
            assert!(
                (p >> 16 & 255) <= a && (p >> 8 & 255) <= a && (p & 255) <= a,
                "cor mais forte que a transparência: {p:08x} em {c:?}"
            );
        }
        self.camadas.insert(format!("{c:?}"), (x, y, opacidade));
    }
    fn esconder(&mut self, c: Camada) {
        self.camadas.remove(&format!("{c:?}"));
    }
    fn para_frente(&mut self) {}
    fn segurar_mouse(&mut self, sim: bool) {
        self.seguro = sim;
    }
    fn seta(&mut self, _: Seta) {}
    fn ritmo(&mut self, ms: u32) {
        self.ritmo = ms;
    }
    fn tocar(&mut self, _: Wav) {
        self.tocou += 1;
    }
    fn fonte(&self, _: Peso) -> Option<Vec<u8>> {
        std::env::var_os("NIX_FONTE").and_then(|f| std::fs::read(f).ok())
    }
    fn pasta(&self) -> PathBuf {
        self.pasta.clone()
    }
    fn descansar(&mut self) {}
    fn area_livre(&self, _: i32, _: i32) -> (Tela, f32) {
        (Tela { x: 0, y: 0, l: 1920, a: 1032 }, 1.0)
    }
    fn telinha_abrir(&mut self, titulo: &str, lugar: Tela) {
        assert!(self.telinha.is_none());
        self.telinha = Some((titulo.into(), lugar));
    }
    fn telinha_desenhar(&mut self, img: &Imagem, linhas: Range<usize>) {
        let t = self.telinha.as_ref().unwrap().1;
        assert_eq!((img.larg as i32, img.alt as i32), (t.l, t.a));
        assert!(linhas.end <= img.alt);
        assert!(img.pontos.iter().all(|p| p >> 24 == 255), "a telinha não tem transparência");
        self.linhas += linhas.len();
    }
    fn telinha_mover(&mut self, x: i32, y: i32) {
        let t = &mut self.telinha.as_mut().unwrap().1;
        (t.x, t.y) = (x, y);
    }
    fn telinha_focar(&mut self) {}
    fn telinha_fechar(&mut self) {
        self.telinha = None;
    }
    fn nome(&self) -> &'static str {
        "Windows"
    }
    fn com_sistema(&self) -> bool {
        self.com_sistema
    }
    fn mudar_com_sistema(&mut self, ligar: bool) {
        self.com_sistema = ligar;
    }
    fn pintar_icone(&mut self, cor: usize) {
        self.icone = Some(cor);
    }
    fn narrador(&self) -> Narrar {
        |_| Some(crate::nucleo::voz::GRAVADA.to_vec())
    }
    fn internet(&self) -> Baixar {
        self.baixar
    }
    fn arquivo(&self) -> &'static str {
        "Nix.exe"
    }
    fn programa(&self) -> PathBuf {
        self.pasta.join("Nix.exe")
    }
    fn abrir_pagina(&mut self, _: &str) {
        self.paginas += 1;
    }
    fn reabrir(&mut self) {
        self.reabriu += 1;
    }
}

fn som() -> &'static Som {
    Box::leak(Box::new(Som::novo()))
}

/// Passa o tempo de `de` até `ate`, no passo de 15 ms.
fn passar(a: &mut App, s: &mut Falso, de: f64, ate: f64) -> f64 {
    let mut t = de;
    while t < ate {
        t += 0.015;
        a.quadro(t, s);
    }
    t
}

fn com(nome: &str, ajustes: &str, escondida: bool) -> (App, Falso, &'static Som) {
    let mut s = Falso::novo(nome);
    std::fs::write(s.pasta.join("ajustes.txt"), ajustes).unwrap();
    let som = som();
    let a = App::nova(&Opcoes { escondida, ..Default::default() }, som, &mut s);
    (a, s, som)
}

#[test]
fn escondida_nao_poe_nada_na_tela() {
    let (mut a, mut s, _) = com("escondida", "960;133;0.750;1;0;0;6", true);
    passar(&mut a, &mut s, 0.0, 3.0);
    assert!(s.camadas.is_empty());
    assert_eq!(s.ritmo, 400);
}

#[test]
fn entrada_termina_no_lugar_guardado_e_some_sozinha() {
    let (mut a, mut s, _) = com("entrada", "300;400;1.000;0;1;1;2", false);
    let t = passar(&mut a, &mut s, 0.0, 2.0);
    assert!(s.tem(Camada::Bolinha) && s.tem(Camada::Sombra) && s.tem(Camada::Gota(0)));
    let t = passar(&mut a, &mut s, t, 8.0);
    assert_eq!(s.tocou, 1);
    assert!(a.abertura.is_none() && !s.tem(Camada::Gota(0)));
    assert_eq!(a.centro, (300, 400));
    passar(&mut a, &mut s, t, 20.0);
    assert!(s.camadas.is_empty());
}

#[test]
fn muda_por_padrao() {
    let (mut a, mut s, _) = com("muda", "300;400;1.000;0;0;1;2", false);
    passar(&mut a, &mut s, 0.0, 9.0);
    assert_eq!(s.tocou, 0);
}

#[test]
fn conversa_faz_aparecer_reagir_e_sumir() {
    let (mut a, mut s, som) = com("conversa", "960;133;0.750;0;0;1;0", true);
    let t = passar(&mut a, &mut s, 0.0, 1.0);
    som.conversando.store(true, Relaxed);
    let t = passar(&mut a, &mut s, t, 10.0); // chamada nova: faz a entrada
    assert!(s.tem(Camada::Bolinha) && a.abertura.is_none());
    let parada = a.bola.raio_atual;
    som.guardar_pico(0.5);
    let t = passar(&mut a, &mut s, t, 11.0);
    assert!(a.bola.raio_atual > parada * 1.15, "{} contra {parada}", a.bola.raio_atual);
    som.guardar_pico(0.0);
    let t = passar(&mut a, &mut s, t, 13.0);
    assert!((a.bola.raio_atual / parada - 1.0).abs() < 0.04);
    // Desligar e ligar o microfone na mesma chamada não repete a entrada.
    som.conversando.store(false, Relaxed);
    let t = passar(&mut a, &mut s, t, 20.0);
    assert!(s.camadas.is_empty());
    som.conversando.store(true, Relaxed);
    let t = passar(&mut a, &mut s, t, 20.1);
    assert!(a.abertura.is_none());
    passar(&mut a, &mut s, t, 21.0);
    assert!(s.tem(Camada::Bolinha));
}

#[test]
fn botoes_arraste_e_cadeado() {
    let (mut a, mut s, som) = com("botoes", "960;500;1.000;0;0;1;8", true);
    som.saida_fechou.store(false, Relaxed);
    som.conversando.store(true, Relaxed);
    let mut t = passar(&mut a, &mut s, 0.0, 1.0);
    s.mouse = (960, 500);
    t = passar(&mut a, &mut s, t, 2.0);
    assert!(a.barra > 0.9);
    let clicar = |a: &mut App, s: &mut Falso, i: usize, t: f64| {
        let (q, c) = (a.lugar_do_botao(i), a.canto());
        s.mouse = (c.0 + (q.x + q.l / 2.0) as i32, c.1 + (q.y + q.a / 2.0) as i32);
        a.apertar(t, s);
        a.soltar(s);
        passar(a, s, t, t + 0.6)
    };
    t = clicar(&mut a, &mut s, 2, t);
    assert!((a.ajustes.tamanho - 1.15).abs() < 1e-3);
    t = clicar(&mut a, &mut s, 1, t);
    assert!((a.ajustes.tamanho - 1.0).abs() < 1e-3);
    // Arrasta até fora da tela: ela para na borda.
    s.mouse = a.centro;
    t = passar(&mut a, &mut s, t, t + 0.1);
    a.apertar(t, &mut s);
    assert!(s.seguro);
    s.mouse = (5000, 5000);
    a.mover(&mut s);
    a.soltar(&mut s);
    assert!(!s.seguro && a.centro.0 < 1920 && a.centro.1 < 1080);
    s.mouse = a.centro;
    t = passar(&mut a, &mut s, t, t + 1.0);
    // Trancada: só o cadeado responde.
    t = clicar(&mut a, &mut s, 0, t);
    assert!(a.ajustes.trancada);
    let onde = a.centro;
    s.mouse = onde;
    t = passar(&mut a, &mut s, t, t + 0.3);
    a.apertar(t, &mut s);
    assert!(a.pega.is_none());
    a.roda(true, &mut s);
    assert!((a.ajustes.tamanho - 1.0).abs() < 1e-3);
    t = clicar(&mut a, &mut s, 0, t);
    assert!(!a.ajustes.trancada);
    // Minimizar esconde, e as escolhas ficam guardadas.
    t = clicar(&mut a, &mut s, 4, t);
    passar(&mut a, &mut s, t, t + 2.0);
    assert!(s.camadas.is_empty());
    let guardado = Ajustes::ler(&std::fs::read_to_string(s.pasta.join("ajustes.txt")).unwrap());
    assert_eq!(guardado, a.ajustes);
    assert_eq!(guardado.lugar, Some(onde));
}

#[test]
fn todas_as_cores_e_tamanhos_desenham_sem_erro() {
    for cor in 0..TODAS.len() {
        for tamanho in ["0.400", "0.750", "2.000"] {
            let (mut a, mut s, som) = com(&format!("cor{cor}-{tamanho}"), &format!("700;500;{tamanho};0;0;1;{cor}"), true);
            som.saida_fechou.store(false, Relaxed);
            som.conversando.store(true, Relaxed);
            som.guardar_pico(0.9);
            s.mouse = (700, 500);
            passar(&mut a, &mut s, 0.0, 0.5);
            assert!(s.tem(Camada::Bolinha));
        }
    }
}

/// Clica num ponto da telinha, em pontos dela (escala 1).
fn tocar_em(a: &mut App, s: &mut Falso, x: i32, y: i32, t: f64) -> f64 {
    a.telinha_apertar(x, y, t, s);
    a.telinha_soltar();
    passar(a, s, t, t + 0.6)
}

#[test]
fn primeira_vez_mostra_o_guia_e_depois_a_entrada() {
    let mut s = Falso::novo("guia");
    let _ = std::fs::remove_file(s.pasta.join("ajustes.txt"));
    let mut a = App::nova(&Opcoes::default(), som(), &mut s);
    assert_eq!(s.telinha.as_ref().unwrap().0, "Nix: como usar");
    let mut t = passar(&mut a, &mut s, 0.0, 1.0);
    assert!(s.camadas.is_empty());
    // Passa por todas as páginas pela seta; na das cores, escolhe a azul; na da voz, liga a voz.
    for pagina in 0..8 {
        if pagina == 4 {
            t = tocar_em(&mut a, &mut s, 360 - 306 + 2 * 68, 400, t);
            assert_eq!((a.ajustes.cor, s.icone), (2, Some(2)));
        }
        if pagina == 6 {
            t = tocar_em(&mut a, &mut s, 260, 409, t);
            assert!(a.ajustes.com_voz);
        }
        if pagina == 7 {
            t = tocar_em(&mut a, &mut s, 360, 409, t);
            assert!(s.com_sistema);
        }
        t = tocar_em(&mut a, &mut s, 674, 150, t);
    }
    assert!(s.telinha.is_some());
    t = tocar_em(&mut a, &mut s, 360, 417, t); // Começar
    assert!(s.telinha.is_none() && a.abertura.is_some());
    passar(&mut a, &mut s, t, t + 9.0);
    assert_eq!(s.tocou, 1);
    assert_eq!(a.centro, (960, 133));
    // Da próxima vez, o guia não aparece.
    App::nova(&Opcoes::default(), som(), &mut s);
    assert!(s.telinha.is_none());
}

#[test]
fn menu_faz_tudo_o_que_promete() {
    let (mut a, mut s, som) = com("menu", "960;500;1.300;0;0;1;0", true);
    som.saida_fechou.store(false, Relaxed);
    som.conversando.store(true, Relaxed);
    let mut t = passar(&mut a, &mut s, 0.0, 1.0);
    a.abrir_menu(t, &mut s);
    let lugar = s.telinha.as_ref().unwrap().1;
    assert!(lugar.x > 960 + 75 || lugar.x + lugar.l < 960 - 75, "o Menu abriu embaixo da bolinha");
    t = passar(&mut a, &mut s, t, t + 0.5);
    // Parado, só a bolinha é desenhada de novo.
    s.linhas = 0;
    a.quadro(t + 0.02, &mut s);
    assert!(s.linhas < 200, "{}", s.linhas);
    // Passar o mouse numa cor não escolhe; clicar, sim.
    a.telinha_mover(250 + 22, 228, &mut s);
    t = passar(&mut a, &mut s, t, t + 0.3);
    assert_eq!(a.ajustes.cor, 0);
    t = tocar_em(&mut a, &mut s, 250 + 22, 228, t);
    assert_eq!((a.ajustes.cor, s.icone), (5, Some(5)));
    let linha = |i: i32| 272 + 24 + i * 48 + if i > 2 { 12 } else { 0 };
    t = tocar_em(&mut a, &mut s, 200, linha(0), t);
    assert!(a.ajustes.com_voz);
    t = tocar_em(&mut a, &mut s, 200, linha(1), t);
    std::thread::sleep(std::time::Duration::from_millis(200));
    t = passar(&mut a, &mut s, t, t + 0.1);
    assert!(!a.ajustes.voz_natural && s.tocou == 1);
    t = tocar_em(&mut a, &mut s, 200, linha(2), t);
    assert!(s.com_sistema && a.com_sistema);
    t = tocar_em(&mut a, &mut s, 200, linha(3), t);
    assert_eq!((a.centro, a.ajustes.tamanho), ((960, 133), TAMANHO_PADRAO));
    // Arrasta pelo fundo.
    s.mouse = (lugar.x + 60, lugar.y + 100);
    a.telinha_apertar(60, 100, t, &mut s);
    s.mouse = (lugar.x + 90, lugar.y + 140);
    a.telinha_mover(90, 140, &mut s);
    a.telinha_soltar();
    let depois = s.telinha.as_ref().unwrap().1;
    assert_eq!((depois.x, depois.y), (lugar.x + 30, lugar.y + 40));
    // Teclado: desce até "Como usar a Nix" e entra.
    for _ in 0..5 {
        a.telinha_tecla(Tecla::Baixo, t, &mut s);
    }
    a.telinha_tecla(Tecla::Entra, t, &mut s);
    assert_eq!(s.telinha.as_ref().unwrap().0, "Nix: como usar");
    a.telinha_tecla(Tecla::Sai, t, &mut s);
    assert!(s.telinha.is_none() && a.abertura.is_none());
    assert_eq!(Ajustes::ler(&std::fs::read_to_string(s.pasta.join("ajustes.txt")).unwrap()), a.ajustes);
}

#[test]
fn atualizacao_pelo_menu() {
    let (mut a, mut s, _) = com("atualiza", "960;500;1.000;0;0;1;0", true);
    std::fs::write(s.programa(), "velho").unwrap();
    a.abrir_menu(0.0, &mut s);
    let mut t = 0.0;
    let mut clicar = |a: &mut App, s: &mut Falso| {
        t = tocar_em(a, s, 200, 272 + 24 + 5 * 48 + 12, t);
        std::thread::sleep(std::time::Duration::from_millis(150));
        t = passar(a, s, t, t + 0.1);
    };
    clicar(&mut a, &mut s); // sem internet
    assert!(matches!(a.atualizacao, Atualizacao::Falhou));
    clicar(&mut a, &mut s);
    assert_eq!(s.paginas, 1);
    s.baixar = |_| Ok(b"[]".to_vec());
    clicar(&mut a, &mut s);
    assert!(matches!(a.atualizacao, Atualizacao::EmDia));
    s.baixar = |url| {
        Ok(if url.starts_with("https://api.github.com/") {
            br#"[{"tag_name":"rust-v99.0.0","assets":[{"name":"Nix.exe","digest":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}]}]"#.to_vec()
        } else {
            b"abc".to_vec()
        })
    };
    clicar(&mut a, &mut s);
    assert!(matches!(a.atualizacao, Atualizacao::TemNova(_)));
    assert_eq!(s.reabriu, 0);
    clicar(&mut a, &mut s);
    assert_eq!(s.reabriu, 1);
    assert_eq!(std::fs::read(s.programa()).unwrap(), b"abc");
}

#[test]
fn frase_propria_usa_a_voz_do_sistema() {
    for (com_voz, tocou) in [("1", 1), ("0", 0)] {
        let mut s = Falso::novo(&format!("frase{com_voz}"));
        std::fs::write(s.pasta.join("ajustes.txt"), format!("300;400;1.000;0;{com_voz};1;0")).unwrap();
        std::fs::write(s.pasta.join("apresentacao.txt"), "Oi, eu sou o Claude").unwrap();
        let mut a = App::nova(&Opcoes::default(), som(), &mut s);
        std::thread::sleep(std::time::Duration::from_millis(100));
        passar(&mut a, &mut s, 0.0, 10.0);
        assert_eq!(s.tocou, tocou);
        assert!(a.abertura.is_none());
    }
}

/// Grava as telas em PAM (com transparência), para olhar: `NIX_FOTOS=<pasta> NIX_FONTE=<letra.ttf> cargo test fotos -- --ignored`
#[test]
#[ignore = "só para olhar o resultado"]
fn fotos() {
    let pasta = PathBuf::from(std::env::var_os("NIX_FOTOS").expect("diga a pasta em NIX_FOTOS"));
    let gravar = |img: &Imagem, nome: &str| {
        let mut f = format!("P7\nWIDTH {}\nHEIGHT {}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n", img.larg, img.alt).into_bytes();
        for p in &img.pontos {
            let k = |d: u32| ((p >> d & 255) * 255).checked_div(p >> 24).unwrap_or(0) as u8;
            f.extend([k(16), k(8), k(0), (p >> 24) as u8]);
        }
        std::fs::write(pasta.join(nome), f).unwrap();
    };
    let foto = |a: &App, nome: &str| gravar(&a.img, nome);
    let (mut a, mut s, _) = com("fotos", "960;500;0.750;0;0;1;0", false);
    let t = passar(&mut a, &mut s, 0.0, 4.6);
    foto(&a, "1-apresentacao.pam");
    let t = passar(&mut a, &mut s, t, 9.0);
    s.mouse = a.centro;
    let t = passar(&mut a, &mut s, t, 10.0);
    let (q, c) = (a.lugar_do_botao(3), a.canto());
    s.mouse = (c.0 + (q.x + q.l / 2.0) as i32, c.1 + (q.y + q.a / 2.0) as i32);
    let t = passar(&mut a, &mut s, t, 10.2);
    foto(&a, "2-botoes.pam");
    a.trancar(t, &mut s);
    let t = passar(&mut a, &mut s, t, 11.0);
    foto(&a, "3-trancada.pam");
    a.abrir_menu(t, &mut s);
    let mut t = passar(&mut a, &mut s, t, t + 0.5);
    let tela = |a: &App, nome: &str| gravar(&a.telinha.as_ref().unwrap().base.img, nome);
    a.telinha_mover(200, 300, &mut s);
    t = passar(&mut a, &mut s, t, t + 0.1);
    tela(&a, "4-menu.pam");
    a.telinha_fechar(t, &mut s);
    a.abrir_guia(false, t, &mut s);
    for i in 0..9 {
        t = passar(&mut a, &mut s, t, t + 1.4);
        tela(&a, &format!("5-guia{i}.pam"));
        a.telinha_tecla(Tecla::Direita, t, &mut s);
    }
}
