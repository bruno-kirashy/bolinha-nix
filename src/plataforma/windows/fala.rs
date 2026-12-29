//! A apresentação falada com a voz em português que já vem no Windows. Sem internet e sem IA.
use windows::Win32::Foundation::HGLOBAL;
use windows::Win32::Media::Audio::{WAVE_FORMAT_PCM, WAVEFORMATEX};
use windows::Win32::Media::Speech::*;
use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
use windows::Win32::System::Com::*;
use windows::core::{GUID, HSTRING, w};

const TAXA: u32 = 22050;
const WAVE: GUID = GUID::from_u128(0xc31adbae_527f_4ff5_a230_f62bb61ff70c); // SPDFID_WaveFormatEx

/// Roda numa linha só dela: carregar a voz demora um pouco.
pub fn narrar(frase: &str) -> Option<Vec<u8>> {
    // SAFETY: tudo é criado, usado e devolvido aqui; `CoUninitialize` só vem depois de soltar os objetos.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().ok()?;
        let r = gerar(frase).ok();
        CoUninitialize();
        r
    }
}

unsafe fn gerar(frase: &str) -> windows::core::Result<Vec<u8>> {
    // SAFETY: chamadas comuns do Windows, com objetos vivos.
    unsafe {
        let vozes: ISpObjectTokenCategory = CoCreateInstance(&SpObjectTokenCategory, None, CLSCTX_ALL)?;
        vozes.SetId(SPCAT_VOICES, false)?;
        // 416 é o português do Brasil e 816 o de Portugal; feminina, se houver.
        let uma = |idioma| vozes.EnumTokens(idioma, w!("Gender=Female")).and_then(|v| v.Item(0));
        let qual = uma(w!("Language=416")).or_else(|_| uma(w!("Language=816")))?;

        let formato = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: TAXA,
            nAvgBytesPerSec: TAXA * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let memoria = CreateStreamOnHGlobal(HGLOBAL::default(), true)?;
        let saida: ISpStream = CoCreateInstance(&SpStream, None, CLSCTX_ALL)?;
        saida.SetBaseStream(&memoria, &WAVE, &formato)?;
        let voz: ISpVoice = CoCreateInstance(&SpVoice, None, CLSCTX_ALL)?;
        voz.SetVoice(&qual)?;
        voz.SetOutput(&saida, false)?;
        voz.Speak(&HSTRING::from(frase), SPF_IS_NOT_XML.0 as u32, None)?;

        let mut total = 0u64;
        memoria.Seek(0, STREAM_SEEK_END, Some(&mut total))?;
        memoria.Seek(0, STREAM_SEEK_SET, None)?;
        let mut som = vec![0u8; total as usize];
        let mut lidos = 0;
        memoria.Read(som.as_mut_ptr().cast(), som.len() as u32, Some(&mut lidos)).ok()?;
        som.truncate(lidos as usize);
        Ok(com_cabecalho(&som))
    }
}

fn com_cabecalho(som: &[u8]) -> Vec<u8> {
    let n = som.len() as u32;
    let mut w = Vec::with_capacity(som.len() + 44);
    w.extend(b"RIFF");
    w.extend((n + 36).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend([1, 0, 1, 0]); // sem compressão, um canal
    w.extend(TAXA.to_le_bytes());
    w.extend((TAXA * 2).to_le_bytes());
    w.extend([2, 0, 16, 0]);
    w.extend(b"data");
    w.extend(n.to_le_bytes());
    w.extend(som);
    w
}

#[cfg(test)]
mod testes {
    /// Não toca nada, só gera: `cargo test voz_do_windows -- --ignored --nocapture`
    #[test]
    #[ignore = "precisa de uma voz em português instalada"]
    fn voz_do_windows() {
        let wav = super::narrar("Oi, eu sou o Claude").expect("sem voz");
        let v = crate::nucleo::voz::Voz::nova(wav.into()).unwrap();
        let pico = (0..200).map(|i| v.pico_em(i as f64 * 0.015)).fold(0.0, f32::max);
        println!("dura {:.2} s, pico {pico:.2}", v.duracao);
        assert!(v.duracao > 0.6 && v.duracao < 5.0 && pico > 0.1);
    }
}
