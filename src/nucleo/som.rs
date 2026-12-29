//! O que a parte do som, que roda à parte, conta para a bolinha. Só números: nunca áudio.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

pub struct Som {
    pico: AtomicU32,
    pub conversando: AtomicBool,
    /// Só mede o volume com a bolinha na tela.
    pub atenta: AtomicBool,
    /// Só é chamada nova se o alto-falante do app chegou a fechar desde a última; desligar e ligar o microfone não conta.
    pub saida_fechou: AtomicBool,
}

impl Som {
    pub const fn novo() -> Self {
        Self {
            pico: AtomicU32::new(0),
            conversando: AtomicBool::new(false),
            atenta: AtomicBool::new(false),
            saida_fechou: AtomicBool::new(true),
        }
    }
    pub fn pico(&self) -> f32 {
        f32::from_bits(self.pico.load(Relaxed))
    }
    pub fn guardar_pico(&self, v: f32) {
        self.pico.store(v.to_bits(), Relaxed);
    }
    pub fn conversando(&self) -> bool {
        self.conversando.load(Relaxed)
    }
    pub fn chamada_nova(&self) -> bool {
        self.saida_fechou.swap(false, Relaxed)
    }
}
