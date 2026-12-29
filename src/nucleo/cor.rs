//! As cores que a pessoa pode escolher. O laranja é o da imagem original; as outras repetem o mesmo degradê,
//! do tom claro no alto ao escuro embaixo, trocando só os tons.

pub type Rgb = [u8; 3];

pub struct Cor {
    pub nome: &'static str,
    pub escuro: Rgb,
    pub meio: Rgb,
    pub claro: Rgb,
    pub brilho: Rgb,
    /// Botões acesos e detalhes das telinhas.
    pub destaque: Rgb,
    /// Contorno fino, para o branco não sumir no fundo claro.
    pub fio: Option<Rgb>,
    /// Luz macia de um lado só, como se ela brilhasse ali.
    pub vidro: Option<Rgb>,
}

const fn cor(nome: &'static str, escuro: Rgb, meio: Rgb, claro: Rgb, brilho: Rgb, destaque: Rgb) -> Cor {
    Cor {
        nome,
        escuro,
        meio,
        claro,
        brilho,
        destaque,
        fio: None,
        vidro: None,
    }
}

/// A posição na lista é o que fica guardado em `ajustes.txt`: cor nova entra sempre no fim.
#[rustfmt::skip]
pub static TODAS: [Cor; 10] = [
    cor("Laranja", [255, 60, 8], [0, 0, 0], [255, 180, 28], [255, 225, 120], [255, 106, 5]),
    cor("Verde", [0, 132, 72], [18, 184, 84], [150, 236, 84], [225, 255, 180], [20, 176, 82]),
    cor("Azul", [18, 62, 236], [20, 124, 255], [70, 212, 255], [200, 244, 255], [38, 128, 255]),
    cor("Vermelho", [172, 0, 38], [230, 18, 46], [255, 112, 104], [255, 208, 198], [232, 34, 58]),
    cor("Roxo", [84, 22, 204], [136, 58, 246], [216, 146, 255], [240, 214, 255], [146, 80, 248]),
    cor("Rosa", [214, 22, 122], [250, 72, 162], [255, 176, 210], [255, 228, 240], [246, 78, 160]),
    Cor { fio: Some([150, 155, 170]), ..cor("Branco", [200, 205, 217], [234, 237, 243], [255, 255, 255], [255, 255, 255], [234, 236, 242]) },
    Cor { vidro: Some([124, 130, 154]), ..cor("Dark", [14, 14, 18], [22, 22, 28], [92, 95, 110], [150, 154, 172], [112, 114, 128]) },
    Cor { vidro: Some([255, 112, 20]), ..cor("Dark Orange", [8, 8, 11], [14, 14, 19], [88, 91, 106], [150, 154, 172], [255, 106, 5]) },
    Cor { vidro: Some([255, 34, 48]), ..cor("Dark Red", [2, 2, 3], [5, 5, 7], [56, 52, 60], [128, 118, 128], [226, 30, 48]) },
];

impl Cor {
    fn luz(&self) -> f64 {
        let c = |i: usize| (self.destaque[i] as f64 / 255.0).powf(2.2);
        0.2126 * c(0) + 0.7152 * c(1) + 0.0722 * c(2)
    }
    /// Desenhos por cima do destaque: escuros quando ele é claro demais.
    pub fn tinta(&self) -> Rgb {
        if self.luz() > 0.6 { [34, 34, 38] } else { [255, 255, 255] }
    }
    /// Texto dentro de um botão na cor de destaque.
    pub fn letra(&self) -> Rgb {
        if self.luz() > 0.18 { [26, 14, 6] } else { [255, 255, 255] }
    }
    /// `k`: 0 no tom escuro, 1 no claro. Curva macia, sem faixa marcada no meio.
    pub fn tom(&self, k: f32, canal: usize) -> f32 {
        (1.0 - k) * (1.0 - k) * self.escuro[canal] as f32 + 2.0 * k * (1.0 - k) * self.meio[canal] as f32 + k * k * self.claro[canal] as f32
    }
}
