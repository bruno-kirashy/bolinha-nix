//! A parte da `App` que cuida do guia, do Menu e do que se escolhe neles.
use super::*;
use crate::nucleo::atualizar::{self, Nova};
use crate::nucleo::guia::{self, Guia};
use crate::nucleo::painel::{self, Painel};
use crate::nucleo::telinha::{Base, Chave, Conteudo, Estado, Pedido, Tecla, Telinha};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

/// Em que pé está "Verificar atualizações". O recado aparece na própria linha do Menu, e o próximo clique continua dali.
#[derive(Default)]
pub(super) enum Atualizacao {
    #[default]
    Parada,
    Procurando(Receiver<Result<Option<Nova>, String>>),
    EmDia,
    TemNova(Nova),
    Trocando(Receiver<Result<(), String>>),
    Falhou,
}

impl Atualizacao {
    fn recado(&self) -> String {
        match self {
            Self::Parada => format!("Versão {}", atualizar::escrever(atualizar::atual())),
            Self::Procurando(_) => "Procurando...".into(),
            Self::EmDia => "Você já tem a mais nova".into(),
            Self::TemNova(v) => format!("Saiu a {}. Clique para atualizar", atualizar::escrever(v.numero)),
            Self::Trocando(_) => "Atualizando...".into(),
            Self::Falhou => "Não deu certo. Clique para baixar à mão".into(),
        }
    }
}

/// Faz um trabalho demorado fora da linha principal, para a animação não parar.
fn a_parte<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (tx, rx) = channel();
    std::thread::spawn(move || drop(tx.send(f())));
    rx
}

impl App {
    // ---- abrir e fechar

    fn natural_serve(&self) -> bool {
        self.frase == ajustes::FRASE_PADRAO // a gravação só diz a frase padrão
    }

    pub fn abrir_guia(&mut self, com_entrada: bool, agora: f64, s: &mut dyn Sistema) {
        if self.telinha.is_some() {
            return s.telinha_focar();
        }
        self.encerrar_abertura(agora, s);
        self.entrada_depois = com_entrada;
        let t = s.tela_de(0, 0);
        let (area, escala) = s.area_livre(t.x, t.y);
        let base = Base::nova(guia::LARG, guia::ALT, area, escala, s);
        let g = Guia::novo(&self.frase, self.natural_serve(), s.nome());
        self.por_telinha(
            "Nix: como usar",
            Telinha {
                base,
                conteudo: Conteudo::Guia(g),
            },
            s,
        );
    }

    pub fn abrir_menu(&mut self, agora: f64, s: &mut dyn Sistema) {
        if self.telinha.is_some() {
            return s.telinha_focar();
        }
        if matches!(self.atualizacao, Atualizacao::EmDia | Atualizacao::Falhou) {
            self.atualizacao = Atualizacao::Parada;
        }
        self.voltou_em = f64::MIN;
        let (area, escala) = s.area_livre(self.centro.0, self.centro.1);
        let p = Painel::novo(self.natural_serve(), s.nome());
        let mut base = Base::nova(painel::LARG, p.alt(), area, escala, s);
        // Se cairia embaixo da bolinha, abre do lado dela em que há mais espaço.
        let r = (RAIO_BASE * CRESCE * self.tamanho * self.dpi) as i32;
        let (l, a) = (base.img.larg as i32, base.img.alt as i32);
        let (cx, cy) = self.centro;
        if self.visivel(agora) && cx + r > base.x && cx - r < base.x + l && cy + r > base.y && cy - r < base.y + a {
            let folga = (16.0 * base.dpi) as i32;
            let (esq, dir) = (cx - r, cx + r);
            let x = if esq - area.x > area.x + area.l - dir { esq - folga - l } else { dir + folga };
            base.x = x.min(area.x + area.l - l).max(area.x);
        }
        self.por_telinha(
            "Nix: menu",
            Telinha {
                base,
                conteudo: Conteudo::Menu(p),
            },
            s,
        );
    }

    fn por_telinha(&mut self, titulo: &str, t: Telinha, s: &mut dyn Sistema) {
        self.com_sistema = s.com_sistema();
        let lugar = Tela {
            x: t.base.x,
            y: t.base.y,
            l: t.base.img.larg as i32,
            a: t.base.img.alt as i32,
        };
        self.telinha = Some(t);
        s.telinha_abrir(titulo, lugar);
        s.ritmo(15);
    }

    /// Também é chamada quando o sistema pede para fechar a janela.
    pub fn telinha_fechar(&mut self, agora: f64, s: &mut dyn Sistema) {
        if self.telinha.take().is_none() {
            return;
        }
        s.telinha_fechar();
        s.seta(Seta::Normal);
        self.guardar(s);
        self.descansar_em = agora + 5.0;
        if std::mem::take(&mut self.entrada_depois) {
            self.abrir(s); // na primeira vez, o guia vem antes da entrada
        }
        s.ritmo(15);
    }

    // ---- um quadro

    /// Devolve de quantos em quantos milésimos a telinha quer ser desenhada.
    pub(super) fn quadro_da_telinha(&mut self, agora: f64, dt: f32, s: &mut dyn Sistema) -> u32 {
        self.ver_atualizacao(s);
        self.ver_voz(s);
        let recado = self.atualizacao.recado();
        let e = Estado {
            ajustes: &self.ajustes,
            com_sistema: self.com_sistema,
            voltou: agora - self.voltou_em < 2.5,
            recado: &recado,
        };
        let Some(t) = &mut self.telinha else { return u32::MAX };
        let (linhas, ritmo) = t.quadro(agora, dt, &e);
        s.telinha_desenhar(&t.base.img, linhas);
        ritmo
    }

    // ---- mouse e teclado (x e y a partir do canto da telinha, em pontos da tela)

    pub fn telinha_mover(&mut self, x: i32, y: i32, s: &mut dyn Sistema) {
        let Some(t) = &mut self.telinha else { return };
        if t.arrastar(s.mouse()) {
            return s.telinha_mover(t.base.x, t.base.y);
        }
        s.seta(if t.apontar(x, y) { Seta::Mao } else { Seta::Normal });
    }
    pub fn telinha_sair(&mut self) {
        if let Some(t) = &mut self.telinha {
            t.sair();
        }
    }
    pub fn telinha_soltar(&mut self) {
        if let Some(t) = &mut self.telinha {
            t.soltar();
        }
    }
    pub fn telinha_apertar(&mut self, x: i32, y: i32, agora: f64, s: &mut dyn Sistema) {
        let Some(t) = &mut self.telinha else { return };
        t.apontar(x, y);
        let p = t.apertar(s.mouse(), agora);
        self.atender(p, agora, s);
    }
    pub fn telinha_roda(&mut self, para_cima: bool, agora: f64) {
        if let Some(t) = &mut self.telinha {
            t.roda(para_cima, agora);
        }
    }
    pub fn telinha_tecla(&mut self, tecla: Tecla, agora: f64, s: &mut dyn Sistema) {
        let e = Estado {
            ajustes: &self.ajustes,
            com_sistema: self.com_sistema,
            voltou: false,
            recado: "",
        };
        let p = self.telinha.as_mut().and_then(|t| t.tecla(tecla, agora, &e));
        self.atender(p, agora, s);
    }

    // ---- o que se escolhe nelas

    fn atender(&mut self, p: Option<Pedido>, agora: f64, s: &mut dyn Sistema) {
        match p {
            None => {}
            Some(Pedido::Fechar) => self.telinha_fechar(agora, s),
            Some(Pedido::Cor(c)) => self.mudar_cor(c, s),
            Some(Pedido::Trocar(Chave::Falar)) => {
                self.ajustes.com_voz = !self.ajustes.com_voz;
                self.guardar(s);
            }
            Some(Pedido::Trocar(Chave::VozNatural)) => {
                self.ajustes.voz_natural = !self.ajustes.voz_natural;
                self.guardar(s);
                // Toca uma vez, para a pessoa ouvir o que escolheu.
                if self.ajustes.voz_natural {
                    self.voz_chegando = None;
                    s.tocar(GRAVADA.into());
                } else {
                    self.narrar(true, s);
                }
            }
            Some(Pedido::Trocar(Chave::ComSistema)) => {
                s.mudar_com_sistema(!s.com_sistema());
                self.com_sistema = s.com_sistema(); // se o sistema não deixou, a chave volta sozinha
            }
            Some(Pedido::Padrao) => {
                self.voltar_ao_padrao(agora, s);
                self.voltou_em = agora;
            }
            Some(Pedido::ComoUsar) => {
                self.telinha_fechar(agora, s);
                self.abrir_guia(false, agora, s);
            }
            Some(Pedido::Atualizar) => self.atualizar(s),
        }
    }

    fn mudar_cor(&mut self, cor: usize, s: &mut dyn Sistema) {
        if cor != self.ajustes.cor {
            self.ajustes.cor = cor;
            self.guardar(s);
            self.pintar_rastro();
            s.pintar_icone(cor);
        }
    }

    fn voltar_ao_padrao(&mut self, agora: f64, s: &mut dyn Sistema) {
        self.encerrar_abertura(agora, s);
        self.casa = self.lugar_padrao(s);
        self.centro = self.casa;
        self.ajustes.tamanho = TAMANHO_PADRAO;
        self.guardar(s);
    }

    // ---- a voz do sistema

    /// `tocar_ja`: assim que ficar pronta. Sem isso, ela é da apresentação, que espera por ela.
    pub(super) fn narrar(&mut self, tocar_ja: bool, s: &dyn Sistema) {
        let (narrar, fala) = (s.narrador(), self.fala.clone());
        self.voz_chegando = Some((a_parte(move || narrar(&fala)), tocar_ja));
    }

    fn ver_voz(&mut self, s: &mut dyn Sistema) {
        let Some((rx, tocar_ja)) = &self.voz_chegando else { return };
        match rx.try_recv() {
            Err(TryRecvError::Empty) => return,
            Ok(Some(wav)) if *tocar_ja => s.tocar(wav.into()),
            Ok(Some(wav)) => {
                if let (Some(a), Some(voz)) = (&mut self.abertura, Voz::nova(wav.into())) {
                    a.por_voz(voz);
                }
            }
            Ok(None) | Err(TryRecvError::Disconnected) => {} // sem voz em português: só o texto na tela
        }
        self.voz_chegando = None;
    }

    // ---- atualização

    fn atualizar(&mut self, s: &mut dyn Sistema) {
        let (baixar, arquivo) = (s.internet(), s.arquivo());
        self.atualizacao = match std::mem::take(&mut self.atualizacao) {
            Atualizacao::Parada | Atualizacao::EmDia => Atualizacao::Procurando(a_parte(move || atualizar::procurar(baixar, arquivo))),
            Atualizacao::TemNova(v) => {
                let programa = s.programa();
                Atualizacao::Trocando(a_parte(move || atualizar::trocar(baixar, &v, arquivo, &programa)))
            }
            Atualizacao::Falhou => {
                s.abrir_pagina(atualizar::PAGINA);
                Atualizacao::Parada
            }
            ocupada => ocupada,
        };
    }

    fn ver_atualizacao(&mut self, s: &mut dyn Sistema) {
        let nova = match &self.atualizacao {
            Atualizacao::Procurando(rx) => match rx.try_recv() {
                Err(TryRecvError::Empty) => return,
                Ok(Ok(Some(v))) => Atualizacao::TemNova(v),
                Ok(Ok(None)) => Atualizacao::EmDia,
                Ok(Err(_)) | Err(_) => Atualizacao::Falhou,
            },
            Atualizacao::Trocando(rx) => match rx.try_recv() {
                Err(TryRecvError::Empty) => return,
                Ok(Ok(())) => {
                    self.guardar(s);
                    s.reabrir();
                    Atualizacao::Parada
                }
                Ok(Err(_)) | Err(_) => Atualizacao::Falhou,
            },
            _ => return,
        };
        self.atualizacao = nova;
    }
}
