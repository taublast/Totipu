use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Call {
    Curious,
    Purr,
    Chirp,
    Hop,
    Celebrate,
}

// Duration in ms, starting pitch, pitch at crest, ending pitch, volume.
type Coo = (u32, f32, f32, f32, f32);
impl Call {
    fn sounds(self) -> &'static [Coo] {
        match self {
            Self::Curious => &[(105, 315., 420., 365., 0.56), (204, 365., 535., 485., 0.77)],
            Self::Purr => &[(288, 320., 368., 244., 0.72)],
            Self::Chirp => &[(94, 398., 595., 532., 0.72), (165, 490., 732., 537., 0.85)],
            Self::Hop => &[(155, 389., 635., 460., 0.82), (95, 494., 610., 522., 0.55)],
            Self::Celebrate => &[
                (93, 370., 512., 469., 0.68),
                (105, 484., 635., 581., 0.77),
                (283, 530., 745., 425., 0.86),
            ],
        }
    }

    pub fn mouth(self, mut ms: f32) -> f32 {
        for &(duration, _, _, _, volume) in self.sounds() {
            if ms < duration as f32 {
                return envelope(ms / duration as f32) * volume;
            }
            ms -= duration as f32;
        }
        0.
    }
}

fn envelope(t: f32) -> f32 {
    let smooth = |x: f32| {
        let x = x.clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    smooth(t / 0.24) * smooth((1. - t) / 0.56)
}

#[cfg(any(windows, test, target_os = "emscripten", target_os = "android"))]
fn phrase(call: Call) -> Vec<u8> {
    let mut pcm = Vec::new();
    let mut seed = 1327u32;
    let mut breath = 0f32;
    for &(duration, start, crest, end, volume) in call.sounds() {
        let frames = duration * 22050 / 1000;
        let mut phase = 0f32;
        for i in 0..frames {
            let t = i as f32 / (frames - 1) as f32;
            let seconds = i as f32 / 22050.;
            let arch = (t * TAU * 0.5).sin();
            let glide = start + (end - start) * t + (crest - (start + end) * 0.5) * arch;
            let flutter = (seconds * TAU * 8.).sin() * 0.014 + (seconds * TAU * 23.).sin() * 0.004;
            phase += TAU * glide * (1. + flutter) / 22050.;
            // Rounded vowel opening into a soft chirrup, with a little air at either end.
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = (seed as i32 as f32) / 2147483648.;
            breath += 0.29 * (noise - breath);
            let air = breath * (0.14 + 0.34 * (1. - arch));
            let depth = match call {
                Call::Purr => 0.32,
                Call::Celebrate if duration > 200 => 0.24,
                _ => 0.08,
            };
            let ripple = (TAU * (19. + 4. * t) * seconds).sin();
            let vowel = phase.sin()
                + depth * (phase * 0.5).sin()
                + (0.12 + 0.15 * arch) * (phase * 2. + 0.3).sin()
                + 0.075 * arch * (phase * 3. + 1.2).sin()
                + 0.018 * (phase * 4.).sin();
            let sample = (vowel * (1. + depth * ripple) + air) * envelope(t) * volume * 7600.;
            pcm.extend_from_slice(&(sample as i16).to_le_bytes());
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
pub fn speak(kind: Call) {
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
pub fn speak(_: Call) {}
#[cfg(all(target_os = "emscripten", not(test)))]
pub fn speak(kind: Call) {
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
    for (i, call) in [
        Call::Curious,
        Call::Purr,
        Call::Chirp,
        Call::Hop,
        Call::Celebrate,
    ]
    .into_iter()
    .enumerate()
    {
        let w = phrase(call);
        if let Some(folder) = std::env::var_os("TOTIPU_PREVIEW") {
            std::fs::write(
                std::path::PathBuf::from(folder).join(format!("Totipu-{i}.wav")),
                &w,
            )
            .unwrap();
        }
        assert_eq!(
            u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize,
            w.len() - 44
        );
        let peak = w[44..]
            .chunks_exact(2)
            .map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs())
            .max()
            .unwrap();
        assert!((4000..15000).contains(&peak));
        assert_eq!(&w[w.len() - 2..], &[0, 0]);
        assert_eq!(call.mouth(500.), 0.);
        assert_eq!(&w[8..12], b"WAVE");
    }
}
