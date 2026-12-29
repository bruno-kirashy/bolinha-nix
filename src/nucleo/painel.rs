//! O Menu: a bolinha no alto mostrando a cor e, embaixo, as opções.
//! Passar o mouse numa cor mostra como ela fica; clicar escolhe.
use super::bola::Bola;
use super::cor::TODAS;
use super::imagem::{Imagem, Ret};
use super::suave::{Suave, fala_simulada};
use super::telinha::{APAGADO, Base, CLARO, Chave, Chaves, Estado, Lapis, Pedido, Tecla};
use super::texto::{Lado, Letra};
use std::ops::Range;

pub const LARG: f32 = 500.0;
const BOLA_Y: f32 = 100.0;
const RAIO: f32 = 46.0;
const CORES_Y: f32 = 204.0;
const LINHAS_Y: f32 = 272.0;
const ALT_LINHA: f32 = 48.0;
const VAO: f32 = 12.0;
const BEIRA: f32 = 24.0;
const CINZA: [u8; 3] = [150, 150, 158];
const FECHAR: Ret = Ret {
    x: LARG - 48.0,
    y: 14.0,
    l: 34.0,
    a: 34.0,
};

struct Linha {
    nome: String,
    nota: Option<&'static str>,
    pedido: Pedido,
    lugar: Ret,
    /// A primeira do cartão não tem risco em cima.
    primeira: bool,
}

/// Tudo o que muda o desenho, fora a bolinha. Se nada disso mudou, só ela é desenhada de novo.
#[derive(PartialEq, Clone)]
struct Visto {
    vista: Option<usize>,
    aqui: Option<usize>,
    foco: Option<usize>,
    fechar: bool,
    cor: usize,
    chaves: [Option<f32>; 3],
    voltou: bool,
    recado: String,
}

struct Letras {
    nome: Option<Letra>,
    linha: Option<Letra>,
    nota: Option<Letra>,
    topo: Option<Letra>,
}

pub struct Painel {
    linhas: Vec<Linha>,
    cartoes: Vec<Ret>,
    bola: Bola,
    folha: Imagem,
    suave: Suave,
    chaves: Chaves,
    letras: Option<Letras>,
    foco: Option<usize>,
    fala_ate: f64,
    antes: Option<Visto>,
}

fn amostra(i: usize) -> Ret {
    let n = TODAS.len() as f32;
    let passo = ((LARG - 2.0 * BEIRA) / n).min(48.0);
    Ret::novo(LARG / 2.0 + (i as f32 - (n - 1.0) / 2.0) * passo - passo / 2.0, CORES_Y, passo, 48.0)
}

impl Painel {
    /// `natural`: se há a gravação da frase para escolher. `sistema`: o nome dele, para a frase da opção.
    pub fn novo(natural: bool, sistema: &str) -> Self {
        let mut chaves = vec![("Falar na apresentação".to_string(), Some("Pode dar retorno na caixa de som"), Pedido::Trocar(Chave::Falar))];
        if natural {
            chaves.push(("Voz natural".into(), None, Pedido::Trocar(Chave::VozNatural)));
        }
        chaves.push((format!("Abrir junto com o {sistema}"), None, Pedido::Trocar(Chave::ComSistema)));
        let outras = vec![
            ("Voltar ao lugar e tamanho padrão".to_string(), None, Pedido::Padrao),
            ("Como usar a Nix".into(), None, Pedido::ComoUsar),
            ("Verificar atualizações".into(), None, Pedido::Atualizar),
        ];
        let (mut linhas, mut cartoes, mut y) = (Vec::new(), Vec::new(), LINHAS_Y);
        for grupo in [chaves, outras] {
            cartoes.push(Ret::novo(BEIRA, y, LARG - 2.0 * BEIRA, grupo.len() as f32 * ALT_LINHA));
            for (i, (nome, nota, pedido)) in grupo.into_iter().enumerate() {
                linhas.push(Linha {
                    nome,
                    nota,
                    pedido,
                    lugar: Ret::novo(BEIRA, y, LARG - 2.0 * BEIRA, ALT_LINHA),
                    primeira: i == 0,
                });
                y += ALT_LINHA;
            }
            y += VAO;
        }
        Self {
            linhas,
            cartoes,
            bola: Bola::default(),
            folha: Imagem::default(),
            suave: Suave::default(),
            chaves: Chaves::default(),
            letras: None,
            foco: None,
            fala_ate: 0.0,
            antes: None,
        }
    }

    pub fn alt(&self) -> f32 {
        self.cartoes.last().map_or(LINHAS_Y, Ret::baixo) + BEIRA
    }

    fn cor_em(&self, b: &Base) -> Option<usize> {
        (0..TODAS.len()).find(|i| b.sobre(amostra(*i)))
    }
    fn linha_em(&self, b: &Base) -> Option<usize> {
        self.linhas.iter().position(|l| b.sobre(l.lugar))
    }

    pub fn quadro(&mut self, b: &mut Base, agora: f64, dt: f32, e: &Estado) -> (Range<usize>, u32) {
        let andando = self.chaves.andar(e, dt);
        let vista = self.cor_em(b);
        if vista.is_some() {
            self.fala_ate = self.fala_ate.max(agora + 0.3); // ao mostrar uma cor, a bolinha se mexe como numa fala
        }
        let falando = agora < self.fala_ate;
        self.suave.passo(if falando { fala_simulada(agora) } else { 0.0 }, dt);

        let visto = Visto {
            vista,
            aqui: self.linha_em(b),
            foco: self.foco,
            fechar: b.sobre(FECHAR),
            cor: e.ajustes.cor,
            chaves: self.chaves.todas(),
            voltou: e.voltou,
            recado: e.recado.into(),
        };
        let tudo = self.antes.as_ref() != Some(&visto);
        if tudo {
            self.desenhar(b, e, &visto);
            self.antes = Some(visto);
        }

        let n = 2 * (RAIO * b.dpi * 1.5).ceil() as usize;
        self.folha.redimensionar(n, n);
        self.bola
            .desenhar(&mut self.folha, 0, n, RAIO * b.dpi, self.suave.nivel * 0.7, dt, vista.unwrap_or(e.ajustes.cor));
        let (x, y) = ((LARG / 2.0 * b.dpi) as usize - n / 2, (BOLA_Y * b.dpi) as usize - n / 2);
        b.lapis().apagar(y..y + n, x..x + n);
        b.img.por_cima(&self.folha, x as i32, y as i32, 1.0);

        // Parado, ele só respira: metade dos quadros basta.
        let agitado = andando || falando || self.suave.nivel > 0.01 || self.bola.mexendo();
        (if tudo { 0..b.img.alt } else { y..y + n }, if agitado { 15 } else { 33 })
    }

    fn desenhar(&mut self, b: &mut Base, e: &Estado, v: &Visto) {
        let l = self.letras.get_or_insert_with(|| Letras {
            nome: b.media(19.0),
            linha: b.normal(14.5),
            nota: b.normal(12.0),
            topo: b.media(13.5),
        });
        let (alt, larg) = (b.img.alt, b.img.larg);
        let mut p = b.lapis();
        p.apagar(0..alt, 0..larg);
        p.texto(&l.topo, "Menu", BEIRA + 2.0, 31.0, Lado::Esquerda, APAGADO, 1.0);
        fechar(&mut p, v.fechar);

        p.texto(&l.nome, TODAS[v.vista.unwrap_or(v.cor)].nome, LARG / 2.0, 184.0, Lado::Meio, CLARO, 1.0);
        for (i, c) in TODAS.iter().enumerate() {
            let r = amostra(i);
            p.cor(c, r.x + r.l / 2.0, r.y + r.a / 2.0, if v.vista == Some(i) { 15.5 } else { 14.0 }, 1.0, i == v.cor);
        }

        for c in &self.cartoes {
            p.ret(*c, 12.0, [32, 32, 36], 1.0);
        }
        for (i, linha) in self.linhas.iter().enumerate() {
            let r = linha.lugar;
            if !linha.primeira && v.aqui != Some(i) && v.aqui != Some(i - 1) {
                p.linha(&[(BEIRA + 18.0, r.y), (LARG - BEIRA - 18.0, r.y)], [48, 48, 53], 1.0, 1.0);
            }
            let dentro = Ret::novo(r.x + 4.0, r.y + 4.0, r.l - 8.0, r.a - 8.0);
            if v.aqui == Some(i) {
                p.ret(dentro, 9.0, [46, 46, 51], 1.0);
            }
            if v.foco == Some(i) {
                p.contorno(dentro, 9.0, e.cor().destaque, 1.5);
            }
            let (x, meio) = (r.x + 20.0, r.y + r.a / 2.0);
            match linha.nota {
                None => p.texto(&l.linha, &linha.nome, x, meio, Lado::Esquerda, CLARO, 1.0),
                Some(nota) => {
                    p.texto(&l.linha, &linha.nome, x, r.y + 15.5, Lado::Esquerda, CLARO, 1.0);
                    p.texto(&l.nota, nota, x, r.y + 33.5, Lado::Esquerda, CINZA, 1.0);
                }
            }
            if let Pedido::Trocar(c) = linha.pedido {
                p.interruptor(r.dir() - 60.0, meio - 12.0, self.chaves.em(c), 1.0, e.cor());
                continue;
            }
            let estado = match linha.pedido {
                Pedido::Padrao if v.voltou => "Pronto",
                Pedido::Atualizar => &v.recado,
                _ => "",
            };
            p.texto(&l.nota, estado, r.dir() - 40.0, meio, Lado::Direita, CINZA, 1.0);
            let sx = r.dir() - 24.0;
            p.linha(&[(sx - 4.0, meio - 5.0), (sx + 1.0, meio), (sx - 4.0, meio + 5.0)], [130, 130, 138], 1.0, 1.7);
        }
    }

    // ---- mouse e teclado

    pub fn clicavel(&self, b: &Base) -> bool {
        b.sobre(FECHAR) || self.cor_em(b).is_some() || self.linha_em(b).is_some()
    }

    fn escolher(&mut self, cor: usize, agora: f64) -> Option<Pedido> {
        self.fala_ate = agora + 1.2;
        Some(Pedido::Cor(cor))
    }

    pub fn apertar(&mut self, b: &Base, agora: f64) -> Option<Pedido> {
        self.foco = None;
        if b.sobre(FECHAR) {
            return Some(Pedido::Fechar);
        }
        if let Some(c) = self.cor_em(b) {
            return self.escolher(c, agora);
        }
        self.linha_em(b).map(|i| self.linhas[i].pedido)
    }

    pub fn tecla(&mut self, t: Tecla, agora: f64, e: &Estado) -> Option<Pedido> {
        let (n, cores) = (self.linhas.len(), TODAS.len());
        match t {
            Tecla::Sai => return Some(Pedido::Fechar),
            Tecla::Baixo => self.foco = Some(self.foco.map_or(0, |f| (f + 1) % n)),
            Tecla::Cima => self.foco = Some(self.foco.map_or(n - 1, |f| (f + n - 1) % n)),
            Tecla::Direita => return self.escolher((e.ajustes.cor + 1) % cores, agora),
            Tecla::Esquerda => return self.escolher((e.ajustes.cor + cores - 1) % cores, agora),
            Tecla::Entra | Tecla::Espaco => return self.foco.map(|f| self.linhas[f].pedido),
        }
        None
    }
}

fn fechar(p: &mut Lapis, sobre: bool) {
    let (x, y) = (FECHAR.x + FECHAR.l / 2.0, FECHAR.y + FECHAR.a / 2.0);
    if sobre {
        p.disco(x, y, FECHAR.l / 2.0, [56, 56, 61], 1.0);
    }
    let cor = if sobre { CLARO } else { CINZA };
    p.linha(&[(x - 5.0, y - 5.0), (x + 5.0, y + 5.0)], cor, 1.0, 1.8);
    p.linha(&[(x - 5.0, y + 5.0), (x + 5.0, y - 5.0)], cor, 1.0, 1.8);
}
