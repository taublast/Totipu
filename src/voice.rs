// Synthesize short nonsense syllables with pitched harmonics and vowel formants.
#[cfg(any(windows, test, target_os = "emscripten"))]
pub fn phrase(kind: usize) -> Vec<u8> {
    let notes = &[
        [(392., 500., 940.), (466., 350., 2350.), (440., 335., 860.)],
        [(466., 310., 2250.), (554., 660., 1200.), (659., 315., 880.)],
        [(523., 500., 930.), (659., 330., 2320.), (784., 340., 890.)],
    ][kind];
    let mut pcm = Vec::new();
    for (i, &(pitch, f1, f2)) in notes.iter().enumerate() {
        let mut phase = 0f32;
        for n in 0..3528 {
            let t = n as f32 / 3528.;
            let freq = pitch * (0.91 + 0.14 * (t * 3.14).sin() + 0.04 * t);
            phase += std::f32::consts::TAU * freq / 22050.;
            let mut sample = 0.;
            for k in 1..=12 {
                let f = freq * k as f32;
                let peak = |center: f32, width: f32| (-((f - center) / width).powi(2)).exp();
                let gain = 0.24 / k as f32 + 0.34 * peak(f1, 230.) + 0.20 * peak(f2, 270.);
                sample += (phase * k as f32).sin() * gain;
            }
            let attack = if i == 2 { 12. } else { 20. };
            let env = (t * attack).min(1.) * (1. - t).powf(0.7) * ((0.92 - t) * 8.).clamp(0., 1.);
            pcm.extend_from_slice(&((sample * env * 11100.) as i16).to_le_bytes());
        }
    }
    let n = pcm.len() as u32;
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + n).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    for v in [16u32, 0x10001, 22050, 44100, 0x100002] {
        wav.extend(v.to_le_bytes());
    }
    wav.extend(b"data");
    wav.extend(n.to_le_bytes());
    wav.extend(pcm);
    wav
}
#[cfg(all(windows, not(test)))]
pub fn speak(kind: usize) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(move || {
        #[link(name = "winmm")]
        unsafe extern "system" {
            fn PlaySoundW(ptr: *const u8, module: usize, flags: u32) -> i32;
        }
        let wav = phrase(kind);
        // Synchronous memory playback keeps buffer alive until Windows returns.
        unsafe {
            PlaySoundW(wav.as_ptr(), 0, 0x0004 | 0x0002);
        }
        BUSY.store(false, Ordering::Relaxed);
    });
}
#[cfg(any(all(not(windows), not(target_os = "emscripten")), test))]
pub fn speak(_: usize) {}
#[cfg(all(target_os = "emscripten", not(test)))]
pub fn speak(kind: usize) {
    let wav = phrase(kind);
    unsafe { crate::browser::totipu_audio(wav.as_ptr(), wav.len()) }
}
#[test]
fn speech_buffers() {
    for i in 0..3 {
        let w = phrase(i);
        if let Some(folder) = std::env::var_os("TOTIPU_PREVIEW") {
            std::fs::write(
                std::path::PathBuf::from(folder).join(format!("Totipu-{i}.wav")),
                &w,
            )
            .unwrap();
        }
        assert_eq!(w.len(), 44 + 3528 * 6);
        assert_eq!(&w[8..12], b"WAVE");
    }
}
