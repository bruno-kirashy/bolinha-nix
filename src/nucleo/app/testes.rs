//! Usa a Nix inteira num computador de mentira: o mesmo teste vale no Windows e no Linux.
use super::*;
use crate::nucleo::sistema::Tela;
use std::collections::HashMap;
use std::path::PathBuf;

struct Falso {
    mouse: (i32, i32),
    camadas: HashMap<String, (i32, i32, f32)>,
    ritmo: u32,
    tocou: usize,
    seguro: bool,
    pasta: PathBuf,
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
    fn tocar(&mut self, _: &'static [u8]) {
        self.tocou += 1;
    }
    fn fonte(&self) -> Option<Vec<u8>> {
        std::env::var_os("NIX_FONTE").and_then(|f| std::fs::read(f).ok())
    }
    fn pasta(&self) -> PathBuf {
        self.pasta.clone()
    }
    fn descansar(&mut self) {}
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

/// Grava as telas em PAM (com transparência), para olhar: `NIX_FOTOS=<pasta> NIX_FONTE=<letra.ttf> cargo test fotos -- --ignored`
#[test]
#[ignore = "só para olhar o resultado"]
fn fotos() {
    let pasta = PathBuf::from(std::env::var_os("NIX_FOTOS").expect("diga a pasta em NIX_FOTOS"));
    let foto = |a: &App, nome: &str| {
        let mut f = format!("P7\nWIDTH {}\nHEIGHT {}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n", a.img.larg, a.img.alt).into_bytes();
        for p in &a.img.pontos {
            let k = |d: u32| ((p >> d & 255) * 255).checked_div(p >> 24).unwrap_or(0) as u8;
            f.extend([k(16), k(8), k(0), (p >> 24) as u8]);
        }
        std::fs::write(pasta.join(nome), f).unwrap();
    };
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
    passar(&mut a, &mut s, t, 11.0);
    foto(&a, "3-trancada.pam");
}
