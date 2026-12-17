// Synthesize short nonsense syllables with pitched harmonics and vowel formants.
#[cfg(any(windows, test, target_os = "emscripten", target_os = "android"))]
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
#[cfg(all(any(windows, target_os = "android"), not(test)))]
pub fn speak(kind: usize) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(move || {
        let wav = phrase(kind);
        #[cfg(target_os = "android")]
        play_android(&wav[44..]);
        #[cfg(windows)]
        #[link(name = "winmm")]
        unsafe extern "system" {
            fn PlaySoundW(ptr: *const u8, module: usize, flags: u32) -> i32;
        }
        #[cfg(windows)]
        // Synchronous memory playback keeps buffer alive until Windows returns.
        unsafe {
            PlaySoundW(wav.as_ptr(), 0, 0x0004 | 0x0002);
        }
        BUSY.store(false, Ordering::Relaxed);
    });
}
#[cfg(any(
    not(any(windows, target_os = "android", target_os = "emscripten")),
    test
))]
pub fn speak(_: usize) {}
#[cfg(all(target_os = "emscripten", not(test)))]
pub fn speak(kind: usize) {
    let wav = phrase(kind);
    unsafe { crate::browser::totipu_audio(wav.as_ptr(), wav.len()) }
}
#[cfg(all(target_os = "android", not(test)))]
fn play_android(pcm: &[u8]) {
    use ndk::audio::{AudioFormat, AudioStreamBuilder};
    let Ok(builder) = AudioStreamBuilder::new() else {
        return;
    };
    let Ok(stream) = builder
        .channel_count(1)
        .format(AudioFormat::PCM_I16)
        .sample_rate(22050)
        .open_stream()
    else {
        return;
    };
    if stream.request_start().is_err() {
        return;
    }
    // One mono frame per two bytes. Append silence to drain queued samples before close.
    let frames = (pcm.len() / 2) as i32;
    let silence = [0i16; 4410];
    unsafe {
        let _ = stream.write(pcm.as_ptr().cast(), frames, 1_000_000_000);
        let _ = stream.write(silence.as_ptr().cast(), silence.len() as i32, 500_000_000);
    }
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
