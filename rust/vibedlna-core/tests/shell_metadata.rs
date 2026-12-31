//! Pruebas de integración reales de metadatos técnicos del Shell de Windows
//! (`WindowsMediaProbe`).
//!
//! Dependen del handler de propiedades WAV de este Windows y, si se define
//! `VIBEDLNA_TEST_MEDIA`, del handler del archivo indicado; por eso están
//! ignoradas por defecto. Se ejecutan a mano desde `rust/`:
//!
//! ```powershell
//! .\scripts\cargo.ps1 test -p vibedlna-core --test shell_metadata '--' --ignored --nocapture
//! $env:VIBEDLNA_TEST_MEDIA = 'C:\ruta\clip-real.mp4'
//! .\scripts\cargo.ps1 test -p vibedlna-core --test shell_metadata '--' --ignored --nocapture
//! ```

#![cfg(windows)]

use std::fs;
use std::path::Path;
use tempfile::tempdir;
use vibedlna_core::media_description::{MediaProbe, MediaProbeOutcome};
use vibedlna_core::windows_media::WindowsMediaProbe;

/// WAV de prueba: PCM 16 bits, estéreo, 48 kHz.
const SAMPLE_RATE: u32 = 48_000;
const CHANNELS: u16 = 2;
const BITS_PER_SAMPLE: u16 = 16;
/// 21 600 frames a 48 kHz = 0,45 s.
const FRAMES: u32 = 21_600;

#[test]
#[ignore = "depende del handler de propiedades WAV del Shell de Windows; ejecutar con --ignored"]
fn lee_duracion_y_canales_de_un_wav_real_y_devuelve_vacio_para_un_inexistente() {
    let dir = tempdir().expect("crear carpeta temporal");
    let wav = dir.path().join("silencio-estereo-48k.wav");
    let bytes = wav_pcm16_estereo_48k_silencio();
    fs::write(&wav, &bytes).expect("escribir el WAV");
    eprintln!(
        "WAV de prueba: {} ({} bytes, PCM 16 bits, 2 canales, 48 kHz, 0,45 s)",
        wav.display(),
        bytes.len()
    );

    let proveedor = WindowsMediaProbe;
    let resultado = proveedor.probe(&wav);
    eprintln!("MediaProbeOutcome (WAV): {resultado:#?}");

    let ticks = resultado
        .duration_ticks
        .expect("el handler WAV del Shell debería devolver duración");
    assert!(ticks > 0, "la duración debe ser positiva; llegó {ticks}");
    // 0,3 s a 1 s en ticks de 100 ns (10 000 000 por segundo): margen amplio
    // para el redondeo del handler.
    assert!(
        (3_000_000..=10_000_000).contains(&ticks),
        "duración inesperada para 0,45 s: {ticks} ticks ({} s)",
        ticks as f64 / 10_000_000.0
    );
    eprintln!(
        "Duración del WAV: {ticks} ticks ({} s), dentro de 0,3–1 s, correcto.",
        ticks as f64 / 10_000_000.0
    );
    assert_eq!(
        resultado.technical.audio_channels,
        Some(2),
        "el WAV es estéreo; el handler debería informar 2 canales. Resultado: {resultado:#?}"
    );
    eprintln!(
        "Canales del WAV: {:?} (se esperaba Some(2)), correcto.",
        resultado.technical.audio_channels
    );

    // Un archivo inexistente debe fallar limpiamente: sin duración y con todos
    // los campos técnicos vacíos.
    let ausente = dir.path().join("no-existe.wav");
    let vacio = proveedor.probe(&ausente);
    eprintln!("MediaProbeOutcome (inexistente): {vacio:#?}");
    assert_eq!(
        vacio,
        MediaProbeOutcome::default(),
        "un archivo inexistente debe devolver el resultado vacío"
    );
    eprintln!("Archivo inexistente: MediaProbeOutcome::default(), correcto.");
}

#[test]
#[ignore = "opt-in: solo hace algo si VIBEDLNA_TEST_MEDIA apunta a un archivo real; ejecutar con --ignored"]
fn mide_el_archivo_real_de_vibedlna_test_media_si_esta_definido() {
    let valor = match std::env::var("VIBEDLNA_TEST_MEDIA") {
        Ok(valor) if !valor.trim().is_empty() => valor,
        Ok(_) => {
            eprintln!("VIBEDLNA_TEST_MEDIA está vacía; se omite la prueba con archivo real.");
            return;
        }
        Err(_) => {
            eprintln!("VIBEDLNA_TEST_MEDIA no está definida; se omite la prueba con archivo real.");
            return;
        }
    };
    let archivo = Path::new(valor.trim());
    eprintln!("VIBEDLNA_TEST_MEDIA = {}", archivo.display());
    assert!(
        archivo.is_file(),
        "VIBEDLNA_TEST_MEDIA no apunta a un archivo existente: {}",
        archivo.display()
    );

    let resultado = WindowsMediaProbe.probe(archivo);
    eprintln!("MediaProbeOutcome (VIBEDLNA_TEST_MEDIA): {resultado:#?}");

    match resultado.duration_ticks {
        Some(ticks) if ticks > 0 => {
            eprintln!(
                "Duración del archivo real: {ticks} ticks ({} s).",
                ticks as f64 / 10_000_000.0
            );
        }
        otro => panic!(
            "el handler no devolvió una duración positiva para {}: {otro:?}; resultado completo: {resultado:#?}",
            archivo.display()
        ),
    }
}

/// Construye un WAV PCM real: RIFF/WAVE, PCM de 16 bits, 2 canales, 48 kHz y
/// 0,45 s de silencio. Los bytes se escriben a mano; no se usa ningún
/// codificador.
fn wav_pcm16_estereo_48k_silencio() -> Vec<u8> {
    let block_align = CHANNELS * (BITS_PER_SAMPLE / 8); // 4 bytes por frame
    let byte_rate = SAMPLE_RATE * u32::from(block_align); // 192 000 B/s
    let data_size = FRAMES * u32::from(block_align); // 86 400 bytes
    let riff_size = 36 + data_size;

    let mut wav = Vec::with_capacity(44 + data_size as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&riff_size.to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // tamaño del bloque fmt
    wav.extend_from_slice(&1u16.to_le_bytes()); // wFormatTag = PCM
    wav.extend_from_slice(&CHANNELS.to_le_bytes());
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&BITS_PER_SAMPLE.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());
    wav.resize(wav.len() + data_size as usize, 0); // silencio PCM
    assert_eq!(
        wav.len(),
        44 + data_size as usize,
        "tamaño del WAV coherente"
    );
    wav
}
