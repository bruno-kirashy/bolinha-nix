//! O que fica guardado entre uma vez e outra: `ajustes.txt` (o mesmo formato da versão em C#) e `apresentacao.txt`.
use super::cor::TODAS;

pub const TAMANHO_PADRAO: f32 = 0.75;
pub const MENOR_TAMANHO: f32 = 0.4;
pub const MAIOR_TAMANHO: f32 = 2.0;
pub const FRASE_PADRAO: &str = "Oi, eu sou a Nix";

#[derive(Clone, Debug, PartialEq)]
pub struct Ajustes {
    /// Centro da bolinha na tela. Vazio até a pessoa abrir pela primeira vez: aí vale o lugar padrão.
    pub lugar: Option<(i32, i32)>,
    pub tamanho: f32,
    pub trancada: bool,
    /// Vem muda: pelas caixas de som, o microfone ouviria a apresentação.
    pub com_voz: bool,
    pub voz_natural: bool,
    pub cor: usize,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            lugar: None,
            tamanho: TAMANHO_PADRAO,
            trancada: false,
            com_voz: false,
            voz_natural: true,
            cor: 0,
        }
    }
}

impl Ajustes {
    /// `x;y;tamanho;trancada;com_voz;voz_natural;cor`. Arquivo estragado: vale o padrão.
    pub fn ler(texto: &str) -> Self {
        let v: Vec<&str> = texto.trim_start_matches('\u{feff}').split(';').map(str::trim).collect();
        let tentar = || -> Option<Self> {
            Some(Self {
                lugar: Some((v.first()?.parse().ok()?, v.get(1)?.parse().ok()?)),
                tamanho: v.get(2)?.parse::<f32>().ok().filter(|t| t.is_finite())?.clamp(MENOR_TAMANHO, MAIOR_TAMANHO),
                trancada: *v.get(3)? == "1",
                // Até a 1.2 eram cinco campos e a voz vinha ligada sem a pessoa escolher: esses ajustes também começam mudos.
                com_voz: v.len() > 5 && v[4] == "1",
                voz_natural: v.get(5) != Some(&"0"),
                cor: v.get(6).and_then(|c| c.parse().ok()).filter(|c| *c < TODAS.len()).unwrap_or(0),
            })
        };
        tentar().unwrap_or_default()
    }

    pub fn escrever(&self) -> String {
        let (x, y) = self.lugar.unwrap_or_default();
        format!(
            "{x};{y};{:.3};{};{};{};{}",
            self.tamanho, self.trancada as u8, self.com_voz as u8, self.voz_natural as u8, self.cor
        )
    }
}

/// `apresentacao.txt`: a primeira linha troca a frase da tela; a segunda, se houver, é como ela deve ser falada.
pub fn frases(texto: &str) -> (String, String) {
    let mut linhas = texto.trim_start_matches('\u{feff}').lines().map(|l| l.trim().chars().take(80).collect::<String>());
    let frase = linhas.next().filter(|l| !l.is_empty());
    let Some(frase) = frase else {
        return (FRASE_PADRAO.into(), FRASE_PADRAO.into());
    };
    let fala = linhas.next().filter(|l| !l.is_empty()).unwrap_or_else(|| frase.clone());
    (frase, fala)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_e_escreve_igual_a_versao_em_c_sharp() {
        let a = Ajustes::ler("960;133;0.750;1;0;0;6");
        assert_eq!(
            a,
            Ajustes {
                lugar: Some((960, 133)),
                tamanho: 0.75,
                trancada: true,
                com_voz: false,
                voz_natural: false,
                cor: 6
            }
        );
        assert_eq!(a.escrever(), "960;133;0.750;1;0;0;6");
        assert_eq!(Ajustes::ler(&a.escrever()), a);
    }

    #[test]
    fn aceita_arquivo_antigo_ou_estragado() {
        assert!(!Ajustes::ler("10;20;1.2;0;1").com_voz);
        assert_eq!(Ajustes::ler("10;20;1.2;0;1;1").cor, 0);
        for ruim in ["", ";;;", "a;b;c;d", "1;2", "1;2;NaN;0", "99999999999;1;1;1"] {
            assert_eq!(Ajustes::ler(ruim), Ajustes::default(), "{ruim}");
        }
        assert_eq!(Ajustes::ler("1;2;900;0;0;0;77").tamanho, MAIOR_TAMANHO);
        assert_eq!(Ajustes::ler("1;2;900;0;0;0;77").cor, 0);
    }

    #[test]
    fn frase_da_apresentacao() {
        let duas = |t: &str| {
            let (a, b) = frases(t);
            (a.to_string(), b.to_string())
        };
        let par = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(duas(""), par(FRASE_PADRAO, FRASE_PADRAO));
        assert_eq!(duas("  Oi, eu sou o Claude \r\nOi, eu sou o Clód"), par("Oi, eu sou o Claude", "Oi, eu sou o Clód"));
        assert_eq!(duas("Oi\n  "), par("Oi", "Oi"));
        assert_eq!(frases(&"é".repeat(200)).0.chars().count(), 80);
    }
}
