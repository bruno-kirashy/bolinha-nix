//! O cérebro da Nix: decide quando ela aparece, como se mexe e o que cada clique faz.
//! O sistema chama `quadro` no ritmo pedido e avisa dos cliques; tudo o que aparece na tela sai daqui.
use super::abertura::Abertura;
use super::ajustes::{self, Ajustes, MAIOR_TAMANHO, MENOR_TAMANHO, TAMANHO_PADRAO};
use super::bola::{Bola, Sombra};
use super::botoes::{self, Botao};
use super::cor::TODAS;
use super::imagem::{Imagem, Ret, arredondado};
use super::sistema::{Camada, Seta, Sistema};
use super::som::Som;
use super::suave::{Suave, aproximar, fala_simulada};
use super::texto::Letra;
use super::voz::{GRAVADA, Voz};
use std::collections::VecDeque;
use std::io::Write;
use std::sync::atomic::Ordering::Relaxed;

const RAIO_BASE: f32 = 75.0; // bolinha de 150 pontos de largura no tamanho normal
const FOLGA: f32 = 110.0 / 75.0; // espaço em volta para ela crescer com a voz
const CRESCE: f32 = 101.0 / 75.0; // até onde ela chega com voz forte
const ALTURA_PADRAO: f32 = 133.0; // na primeira vez: no alto da tela, bem no centro
const LADO_BOTAO: f32 = 30.0;
const GOTAS: usize = 9;
const FUNDO: [u8; 3] = [24, 22, 22];
const BRANCO: [u8; 3] = [255, 255, 255];

#[derive(Default, Debug)]
pub struct Opcoes {
    /// Mostra a bolinha com uma fala simulada, sem precisar de conversa.
    pub demo: bool,
    /// Abre só no ícone perto do relógio.
    pub escondida: bool,
    /// Anota só números (volume e estado) para conferir a reação.
    pub registro: Option<std::path::PathBuf>,
}

/// O que o menu do botão direito pode fazer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Acao {
    Alternar,
    Trancar,
    Fechar,
}

pub struct App {
    pub ajustes: Ajustes,
    som: &'static Som,
    demo: bool,
    registro: Option<std::fs::File>,
    bola: Bola,
    sombra: Sombra,
    suave: Suave,
    img: Imagem,
    /// Com o menu do botão direito aberto, ela não pula para a frente dele.
    pub menu_aberto: bool,

    centro: (i32, i32),
    casa: (i32, i32),
    tamanho: f32,
    lado: usize,
    dpi: f32,

    ultimo: f64,
    mostrar_ate: f64,
    proximo_registro: f64,
    proxima_frente: f64,
    mouse_visto_em: f64,
    descansar_em: f64,
    /// O que a pessoa escolheu no menu, até a conversa mudar.
    pedido: Option<bool>,
    conversa_antes: bool,
    na_tela: bool,
    /// Distância entre o mouse e o centro enquanto ela é arrastada.
    pega: Option<(i32, i32)>,
    sobre: Option<Botao>,
    /// 0 = sumida, 1 = inteira.
    presenca: f32,
    barra: f32,
    /// 0 = todos os botões, 1 = só o cadeado no meio.
    tranca: f32,

    frase: String,
    abertura: Option<Abertura>,
    letra: Option<Letra>,
    legenda: f32,
    largura_da_frase: f32,
    rastro: Vec<Imagem>,
    caminho: VecDeque<(f64, (f32, f32))>,
}

fn suaviza(v: &mut f32, alvo: f32, dt: f32, tempo: f32, perto: f32) {
    aproximar(v, alvo, dt, tempo);
    if (*v - alvo).abs() < perto {
        *v = alvo;
    }
}

impl App {
    pub fn nova(op: &Opcoes, som: &'static Som, s: &mut dyn Sistema) -> Self {
        let pasta = s.pasta();
        let ajustes = std::fs::read_to_string(pasta.join("ajustes.txt"))
            .map(|t| Ajustes::ler(&t))
            .unwrap_or_default();
        let frase = ajustes::frase(
            &std::fs::read_to_string(pasta.join("apresentacao.txt")).unwrap_or_default(),
        );
        let mut a = Self {
            som,
            demo: op.demo,
            registro: op
                .registro
                .as_ref()
                .and_then(|p| std::fs::File::create(p).ok()),
            bola: Bola::default(),
            sombra: Sombra::default(),
            suave: Suave::default(),
            img: Imagem::default(),
            menu_aberto: false,
            centro: (0, 0),
            casa: (0, 0),
            tamanho: ajustes.tamanho,
            lado: 0,
            dpi: s.escala().max(0.5),
            ultimo: 0.0,
            mostrar_ate: -1.0,
            proximo_registro: 0.0,
            proxima_frente: 0.0,
            mouse_visto_em: -100.0,
            descansar_em: f64::MAX,
            pedido: None,
            conversa_antes: false,
            na_tela: false,
            pega: None,
            sobre: None,
            presenca: 0.0,
            barra: 0.0,
            tranca: if ajustes.trancada { 1.0 } else { 0.0 },
            frase,
            abertura: None,
            letra: None,
            legenda: 0.0,
            largura_da_frase: 0.0,
            rastro: Vec::new(),
            caminho: VecDeque::new(),
            ajustes,
        };
        a.medir();
        a.centro = a.ajustes.lugar.unwrap_or_else(|| a.lugar_padrao(s));
        a.centro = a.dentro_da_tela(a.centro, s);
        a.casa = a.centro;
        if op.escondida {
            s.descansar();
        } else {
            a.abrir(s);
        }
        s.ritmo(15);
        a
    }

    // ---- o que a pessoa pede

    /// As opções do botão direito, com o nome certo para o momento.
    pub fn menu(&self, agora: f64) -> [(Acao, &'static str); 3] {
        [
            (
                Acao::Alternar,
                if self.visivel(agora) {
                    "Minimizar"
                } else {
                    "Mostrar agora"
                },
            ),
            (
                Acao::Trancar,
                if self.ajustes.trancada {
                    "Destrancar"
                } else {
                    "Trancar"
                },
            ),
            (Acao::Fechar, "Fechar a Nix"),
        ]
    }

    /// Minimizada, fica só o ícone perto do relógio. Ela volta com um clique nele ou na próxima conversa.
    pub fn alternar(&mut self, agora: f64, s: &mut dyn Sistema) {
        self.encerrar_abertura(agora, s);
        self.pedido = Some(!self.visivel(agora));
        self.mostrar_ate = 0.0;
        s.ritmo(15);
    }

    pub fn trancar(&mut self, agora: f64, s: &mut dyn Sistema) {
        self.ajustes.trancada = !self.ajustes.trancada;
        self.guardar(s);
        self.mouse_visto_em = agora + 0.9; // dá tempo de ver o cadeado ir e voltar
    }

    /// Abriram o programa de novo com ela já aberta: aparece e se apresenta outra vez.
    pub fn chamar(&mut self, s: &mut dyn Sistema) {
        if self.abertura.is_none() {
            self.pedido = None;
            self.abrir(s);
            s.ritmo(15);
        }
    }

    pub fn visivel(&self, agora: f64) -> bool {
        self.pedido.unwrap_or(
            self.abertura.is_some()
                || self.demo
                || self.som.conversando()
                || agora < self.mostrar_ate,
        )
    }

    // ---- entrada

    /// Ao abrir o programa e em cada chamada nova.
    fn abrir(&mut self, s: &mut dyn Sistema) {
        if self.abertura.is_some() {
            return;
        }
        // A gravação só diz a frase padrão.
        let voz = if self.frase == ajustes::FRASE_PADRAO {
            Voz::nova(GRAVADA)
        } else {
            None
        };
        let corpo = 20.0 * self.dpi;
        self.letra = s.fonte().and_then(|f| Letra::nova(f, corpo));
        self.largura_da_frase = self.letra.as_ref().map_or(0.0, |l| {
            l.largura(&self.frase) + corpo * 0.33 + 22.0 * self.dpi
        });
        self.abertura = Some(Abertura::nova(
            s.tela_de(self.centro.0, self.centro.1),
            self.centro,
            self.ajustes.tamanho,
            voz,
        ));
        self.rastro = (0..GOTAS)
            .map(|i| {
                let n = ((44.0 - i as f32 * 3.6) * self.dpi) as usize;
                let mut g = Imagem::nova(n, n);
                Bola::default().desenhar(
                    &mut g,
                    0,
                    n,
                    n as f32 / 2.0 - 1.0,
                    0.0,
                    0.0,
                    self.ajustes.cor,
                );
                g
            })
            .collect();
    }

    fn encerrar_abertura(&mut self, agora: f64, s: &mut dyn Sistema) {
        if self.abertura.take().is_none() {
            return;
        }
        self.centro = self.casa;
        self.tamanho = self.ajustes.tamanho;
        self.mostrar_ate = agora + 8.0; // fora de conversa, ainda fica uns segundos na tela
        self.legenda = 0.0;
        self.letra = None;
        self.medir();
        self.descansar_em = agora + 4.0;
        for i in 0..self.rastro.len() {
            s.esconder(Camada::Gota(i));
        }
        self.rastro = Vec::new();
        self.caminho = VecDeque::new();
    }

    /// Cada gotinha repete o caminho da bolinha com um pequeno atraso; quando ela para, as gotas se juntam a ela.
    fn mover_rastro(&mut self, agora: f64, s: &mut dyn Sistema) {
        let Some(onde) = self.abertura.as_ref().map(|a| a.onde) else {
            return;
        };
        self.caminho.push_back((agora, onde));
        while self.caminho.len() > 2 && self.caminho[1].0 < agora - 0.8 {
            self.caminho.pop_front();
        }
        let mut c = self.caminho.len() - 1;
        for (i, gota) in self.rastro.iter().enumerate() {
            let quando = agora - 0.034 * (i + 1) as f64;
            while c > 0 && self.caminho[c].0 > quando {
                c -= 1;
            }
            let (t0, mut p) = self.caminho[c];
            if let Some(&(t1, q)) = self.caminho.get(c + 1).filter(|_| t0 <= quando) {
                let f = ((quando - t0) / (t1 - t0).max(1e-4)) as f32;
                p = (p.0 + (q.0 - p.0) * f, p.1 + (q.1 - p.1) * f);
            }
            let longe = (p.0 - onde.0).hypot(p.1 - onde.1);
            let opacidade = self.presenca
                * (longe / (self.raio() + 12.0 * self.dpi)).min(1.0)
                * 0.32
                * (1.0 - i as f32 / GOTAS as f32);
            let meio = gota.larg as f32 / 2.0;
            s.mostrar(
                Camada::Gota(i),
                gota,
                (p.0 - meio) as i32,
                (p.1 - meio) as i32,
                opacidade,
            );
        }
    }

    fn desenhar_legenda(&mut self) {
        let Some(letra) = &self.letra else { return };
        let topo = self.lado as f32 / 2.0 + self.raio() * CRESCE + 3.0 * self.dpi;
        let r = Ret::novo(
            (self.img.larg as f32 - self.largura_da_frase) / 2.0,
            topo,
            self.largura_da_frase,
            self.lado_b() + 2.0 * self.dpi,
        );
        if let Some(f) = arredondado(r, r.a / 2.0) {
            self.img.preencher(&f, FUNDO, 220.0 / 255.0 * self.legenda);
        }
        letra.escrever(
            &mut self.img,
            &self.frase,
            r.x + r.l / 2.0,
            r.y + r.a / 2.0,
            BRANCO,
            self.legenda,
        );
    }

    // ---- ajustes

    fn lugar_padrao(&self, s: &dyn Sistema) -> (i32, i32) {
        let t = s.tela_de(0, 0);
        (t.x + t.l / 2, t.y + (ALTURA_PADRAO * self.dpi) as i32)
    }

    fn guardar(&mut self, s: &dyn Sistema) {
        self.ajustes.lugar = Some(self.casa);
        // Pasta sem permissão de escrita: as escolhas valem só até fechar.
        let _ = std::fs::write(s.pasta().join("ajustes.txt"), self.ajustes.escrever());
    }

    fn mudar_tamanho(&mut self, vezes: f32, s: &dyn Sistema) {
        if self.ajustes.trancada || self.abertura.is_some() {
            return;
        }
        self.ajustes.tamanho = (self.ajustes.tamanho * vezes).clamp(MENOR_TAMANHO, MAIOR_TAMANHO);
        self.guardar(s);
    }

    pub fn voltar_ao_padrao(&mut self, agora: f64, s: &mut dyn Sistema) {
        self.encerrar_abertura(agora, s);
        self.casa = self.lugar_padrao(s);
        self.centro = self.casa;
        self.ajustes.tamanho = TAMANHO_PADRAO;
        self.guardar(s);
    }

    // ---- medidas

    fn raio(&self) -> f32 {
        RAIO_BASE * self.tamanho * self.dpi
    }
    fn lado_b(&self) -> f32 {
        LADO_BOTAO * self.dpi
    }
    fn lado_certo(&self) -> usize {
        2 * (self.raio() * FOLGA).ceil() as usize
    }

    /// Retângulo dos botões dentro da imagem. Ao trancar, ele encolhe até sobrar só o cadeado no meio.
    fn lugar_da_barra(&self, fechada: f32) -> Ret {
        let l = (5.0 - 4.0 * fechada) * self.lado_b() + 8.0 * self.dpi;
        Ret::novo(
            (self.img.larg as f32 - l) / 2.0,
            self.lado as f32 / 2.0 + self.raio() * CRESCE + 3.0 * self.dpi,
            l,
            self.lado_b() + 4.0 * self.dpi,
        )
    }

    fn lugar_do_botao(&self, i: usize) -> Ret {
        // O cadeado acompanha a ponta da barra: desliza do canto para o meio e volta.
        let b = self.lugar_da_barra(if i == 0 { self.tranca } else { 0.0 });
        Ret::novo(
            b.x + 4.0 * self.dpi + i as f32 * self.lado_b(),
            b.y + 2.0 * self.dpi,
            self.lado_b(),
            self.lado_b(),
        )
    }

    fn medir(&mut self) {
        self.lado = self.lado_certo();
        let frase = if self.abertura.is_some() {
            2 * (self.largura_da_frase / 2.0 + 1.0) as usize
        } else {
            0
        };
        let barra = 2 * ((5.0 * self.lado_b() + 12.0 * self.dpi) / 2.0).ceil() as usize;
        let alt = (self.lado as f32 / 2.0 + self.raio() * CRESCE + self.lado_b() + 9.0 * self.dpi)
            .ceil() as usize;
        self.img
            .redimensionar(self.lado.max(frase).max(barra), self.lado.max(alt));
    }

    /// A bolinha e os botões ficam sempre inteiros dentro da tela.
    fn dentro_da_tela(&self, c: (i32, i32), s: &dyn Sistema) -> (i32, i32) {
        let t = s.tela_de(c.0, c.1);
        let r = self
            .raio()
            .max((5.0 * self.lado_b() + 12.0 * self.dpi) / 2.0)
            .ceil() as i32;
        let (cima, baixo) = (self.raio() as i32, (self.img.alt - self.lado / 2) as i32);
        (
            c.0.min(t.x + t.l - r).max(t.x + r),
            c.1.min(t.y + t.a - baixo).max(t.y + cima),
        )
    }

    fn canto(&self) -> (i32, i32) {
        (
            self.centro.0 - (self.img.larg / 2) as i32,
            self.centro.1 - (self.lado / 2) as i32,
        )
    }

    // ---- um quadro da animação

    pub fn quadro(&mut self, agora: f64, s: &mut dyn Sistema) {
        let dt = (agora - self.ultimo).clamp(0.0, 0.1) as f32;
        self.ultimo = agora;

        if agora > self.descansar_em && self.abertura.is_none() && self.suave.nivel < 0.01 {
            self.descansar_em = f64::MAX;
            s.descansar();
        }

        let conversa = self.som.conversando();
        if conversa != self.conversa_antes {
            self.pedido = None;
            self.conversa_antes = conversa;
            if conversa && self.som.chamada_nova() {
                self.abrir(s);
            }
        }
        if let Some(a) = &mut self.abertura {
            if let Some(wav) = a.passo(agora, !self.ajustes.com_voz) {
                s.tocar(wav);
            }
            self.centro = (a.onde.0.round() as i32, a.onde.1.round() as i32);
            self.tamanho = a.tamanho;
            if a.acabou {
                self.encerrar_abertura(agora, s);
            }
        }

        let pico = match &self.abertura {
            Some(a) => a.pico,
            None if self.demo => fala_simulada(agora),
            None => self.som.pico(),
        };
        self.suave.passo(pico, dt);

        let querer = self.visivel(agora);
        aproximar(&mut self.presenca, if querer { 1.0 } else { 0.0 }, dt, 0.14);
        if !querer && self.presenca < 0.01 {
            self.presenca = 0.0;
        }
        self.anotar(agora, conversa, pico);

        if self.presenca <= 0.0 {
            if self.na_tela {
                s.esconder(Camada::Bolinha);
                s.esconder(Camada::Sombra);
                self.na_tela = false;
                self.som.atenta.store(false, Relaxed);
                s.descansar();
            }
            s.ritmo(400); // sumida: quase não trabalha
            return;
        }

        let alvo = self.ajustes.tamanho;
        let mudando = self.abertura.is_some() || (alvo - self.tamanho).abs() > 0.002;
        if self.abertura.is_none() {
            suaviza(&mut self.tamanho, alvo, dt, 0.07, 0.002);
        }
        if self.lado_certo() != self.lado {
            self.medir();
            if self.pega.is_none() && self.abertura.is_none() {
                self.centro = self.dentro_da_tela(self.centro, s);
                self.casa = self.centro;
            }
        }

        self.ver_mouse(agora, s);
        let quer_barra =
            self.abertura.is_none() && (self.pega.is_some() || agora - self.mouse_visto_em < 0.5);
        aproximar(
            &mut self.barra,
            if quer_barra { 1.0 } else { 0.0 },
            dt,
            0.08,
        );
        if !quer_barra && self.barra < 0.02 {
            self.barra = 0.0;
        }
        suaviza(
            &mut self.tranca,
            if self.ajustes.trancada { 1.0 } else { 0.0 },
            dt,
            0.11,
            0.004,
        );

        // Falando ou sendo mexida: cerca de 60 quadros por segundo. Só respirando: metade.
        let botoes_mudando =
            self.barra > 0.0 && (self.barra < 0.98 || (self.tranca > 0.0 && self.tranca < 1.0));
        let agitada = self.suave.nivel > 0.01
            || pico > 0.005
            || self.bola.mexendo()
            || self.presenca < 0.98
            || mudando
            || self.pega.is_some()
            || botoes_mudando;
        s.ritmo(if agitada { 15 } else { 30 });

        self.img.limpar();
        let (x0, raio) = (
            (self.img.larg - self.lado) / 2,
            self.raio() * (0.75 + 0.25 * self.presenca),
        );
        self.bola.desenhar(
            &mut self.img,
            x0,
            self.lado,
            raio,
            self.suave.nivel,
            dt,
            self.ajustes.cor,
        );
        if self.barra > 0.0 {
            self.desenhar_botoes();
        }
        if let Some(a) = &self.abertura {
            let alvo = if a.apresentando { 1.0 } else { 0.0 };
            aproximar(&mut self.legenda, alvo, dt, 0.12);
            if self.legenda > 0.01 {
                self.desenhar_legenda();
            }
        }

        let desce = self.sombra.desenhar(self.bola.raio_atual);
        let n = (self.sombra.img.larg / 2) as i32;
        s.mostrar(
            Camada::Sombra,
            &self.sombra.img,
            self.centro.0 - n,
            self.centro.1 - n + desce,
            self.presenca,
        );
        let (x, y) = self.canto();
        s.mostrar(Camada::Bolinha, &self.img, x, y, self.presenca + 0.02);
        // De tempos em tempos volta para a frente, para nenhuma outra janela "sempre por cima" cobri-la.
        if !self.na_tela || (agora >= self.proxima_frente && !self.menu_aberto) {
            self.proxima_frente = agora + 1.0;
            s.para_frente();
            self.na_tela = true;
            self.som.atenta.store(true, Relaxed);
        }
        self.mover_rastro(agora, s);
    }

    fn anotar(&mut self, agora: f64, conversa: bool, pico: f32) {
        if let Some(f) = self
            .registro
            .as_mut()
            .filter(|_| agora >= self.proximo_registro)
        {
            self.proximo_registro = agora + 0.1;
            let _ = writeln!(
                f,
                "{agora:.1} conversa={} pico={pico:.4} movimento={:.3} naTela={}",
                conversa as u8, self.suave.nivel, self.na_tela as u8
            );
        }
    }

    // ---- mouse e botões

    fn ver_mouse(&mut self, agora: f64, s: &dyn Sistema) {
        let (m, c) = (s.mouse(), self.canto());
        let (x, y) = ((m.0 - c.0) as f32, (m.1 - c.1) as f32);
        let (dx, dy) = (x - self.img.larg as f32 / 2.0, y - self.lado as f32 / 2.0);
        let b = self.lugar_da_barra(0.0);
        let na_bola = dx * dx + dy * dy < self.raio() * self.raio();
        // Com os botões à mostra, o caminho até eles também conta, para não sumirem no meio.
        let na_barra = self.barra > 0.1
            && x >= b.x - 6.0
            && x <= b.dir() + 6.0
            && y >= self.lado as f32 / 2.0
            && y <= b.baixo() + 6.0;
        if na_bola || na_barra {
            self.mouse_visto_em = self.mouse_visto_em.max(agora);
        }
        if self.pega.is_some() {
            return;
        }
        self.sobre = None;
        if self.barra < 0.3 {
            return;
        }
        for (i, b) in botoes::TODOS.into_iter().enumerate() {
            if (i == 0 || (!self.ajustes.trancada && self.tranca < 0.4))
                && self.lugar_do_botao(i).tem(x, y)
            {
                self.sobre = Some(b);
            }
        }
    }

    fn desenhar_botoes(&mut self) {
        let b = self.lugar_da_barra(self.tranca);
        if let Some(f) = arredondado(b, b.a / 2.0) {
            self.img.preencher(&f, FUNDO, 220.0 / 255.0 * self.barra);
        }
        let cor = &TODAS[self.ajustes.cor];
        for (i, botao) in botoes::TODOS.into_iter().enumerate() {
            let q = self.lugar_do_botao(i);
            let a = self.barra
                * if i == 0 {
                    1.0
                } else {
                    (1.0 - self.tranca * 2.5).max(0.0)
                };
            if a <= 0.0 {
                continue;
            }
            let aceso = self.sobre == Some(botao) || (self.pega.is_some() && botao == Botao::Mover);
            let no_limite = (botao == Botao::Menor && self.ajustes.tamanho <= MENOR_TAMANHO)
                || (botao == Botao::Maior && self.ajustes.tamanho >= MAIOR_TAMANHO);
            if aceso
                && let Some(luz) =
                    arredondado(Ret::novo(q.x + 1.0, q.y + 1.0, q.l - 2.0, q.a - 2.0), q.l)
            {
                self.img.preencher(&luz, cor.destaque, a);
            }
            let tinta = if aceso { cor.tinta() } else { BRANCO };
            botoes::desenhar(
                &mut self.img,
                botao,
                self.ajustes.trancada,
                tinta,
                if no_limite { a / 3.0 } else { a },
                q.x + q.l / 2.0,
                q.y + q.a / 2.0,
                self.dpi,
            );
        }
    }

    pub fn apertar(&mut self, agora: f64, s: &mut dyn Sistema) {
        if self.abertura.is_some() {
            self.encerrar_abertura(agora, s); // clicar pula a entrada
            return;
        }
        self.ver_mouse(agora, s);
        match self.sobre {
            Some(Botao::Cadeado) => self.trancar(agora, s),
            _ if self.ajustes.trancada => {}
            Some(Botao::Menor) => self.mudar_tamanho(1.0 / 1.15, s),
            Some(Botao::Maior) => self.mudar_tamanho(1.15, s),
            Some(Botao::Minimizar) => self.alternar(agora, s),
            // Arrasta pela própria bolinha ou pelo botão das setas.
            Some(Botao::Mover) | None => {
                let m = s.mouse();
                self.pega = Some((m.0 - self.centro.0, m.1 - self.centro.1));
                s.segurar_mouse(true);
            }
        }
    }

    pub fn mover(&mut self, s: &mut dyn Sistema) {
        s.seta(match self.sobre {
            Some(Botao::Mover) => Seta::Mover,
            None if !self.ajustes.trancada => Seta::Mover,
            None => Seta::Normal,
            Some(_) => Seta::Mao,
        });
        if let Some(p) = self.pega {
            let m = s.mouse();
            self.centro = (m.0 - p.0, m.1 - p.1);
        }
    }

    /// Também é chamada quando o sistema tira o mouse dela no meio do arraste.
    pub fn soltar(&mut self, s: &mut dyn Sistema) {
        if self.pega.take().is_none() {
            return;
        }
        s.segurar_mouse(false);
        self.dpi = s.escala().max(0.5);
        self.centro = self.dentro_da_tela(self.centro, s);
        self.casa = self.centro;
        self.guardar(s);
    }

    pub fn roda(&mut self, para_cima: bool, s: &mut dyn Sistema) {
        self.mudar_tamanho(if para_cima { 1.08 } else { 1.0 / 1.08 }, s);
    }
}

#[cfg(test)]
mod testes;
