use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Call {
    Curious,
    Peep,
    Chirp,
    Hop,
    Celebrate,
}

#[derive(Clone, Copy)]
enum Syllable {
    Ti,
    Pu,
    To,
    Ya,
    Pi,
    Ha,
}
use Syllable::*;

// Syllable, duration and following pause in ms, pitch contour in Hz, gain.
type Note = (Syllable, u32, u32, [f32; 4], f32);
impl Call {
    fn sounds(self) -> &'static [Note] {
        match self {
            Self::Curious => &[
                (Ti, 139, 34, [510., 585., 502., 451.], 0.85),
                (Pu, 211, 0, [441., 493., 684., 760.], 0.94),
            ],
            Self::Peep => &[(Pu, 216, 0, [514., 658., 507., 363.], 0.86)],
            Self::Chirp => &[
                (Pi, 130, 22, [526., 690., 619., 576.], 0.86),
                (Ya, 211, 0, [580., 806., 730., 503.], 0.91),
            ],
            Self::Hop => &[
                (Ha, 112, 34, [497., 703., 515., 472.], 0.76),
                (Pi, 169, 0, [584., 746., 703., 531.], 0.89),
            ],
            Self::Celebrate => &[
                (To, 145, 21, [435., 553., 510., 476.], 0.82),
                (Ti, 135, 37, [572., 676., 605., 590.], 0.89),
                (Pu, 321, 0, [635., 810., 748., 465.], 1.),
            ],
        }
    }

    pub fn mouth(self, mut ms: f32) -> f32 {
        for &(_, duration, pause, _, volume) in self.sounds() {
            if ms < duration as f32 {
                return envelope(ms / duration as f32) * volume;
            }
            ms -= (duration + pause) as f32;
            if ms < 0. {
                return 0.;
            }
        }
        0.
    }
}

fn envelope(t: f32) -> f32 {
    let smooth = |x: f32| {
        let x = x.clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    smooth(t / 0.16) * smooth((1. - t) / 0.41)
}

#[cfg(any(windows, test, target_os = "emscripten", target_os = "android"))]
fn phrase(call: Call) -> Vec<u8> {
    let mut pcm = Vec::new();
    let mut seed = 729u32;
    let mut previous = 0.;
    for &(syllable, duration, pause, pitch, volume) in call.sounds() {
        let frames = duration * 22050 / 1000;
        let mut phase = 0f32;
        let onset = match syllable {
            Ti | To => 0.026,
            Pu | Pi => 0.018,
            Ha => 0.034,
            Ya => 0.008,
        };
        for i in 0..frames {
            let seconds = i as f32 / 22050.;
            let t = ((seconds - onset) / (duration as f32 * 0.001 - onset)).clamp(0., 1.);
            let segment = ((3. * t) as usize).min(2);
            let x = 3. * t - segment as f32;
            let glide =
                pitch[segment] + (pitch[segment + 1] - pitch[segment]) * x * x * (3. - 2. * x);
            let freq = glide
                * (1. + 0.013 * (TAU * seconds * 10.).sin() + 0.005 * (TAU * seconds * 37.).sin());
            phase += TAU * freq / 22050.;
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = seed as i32 as f32 / 2147483648.;
            let hiss = noise - previous;
            previous = noise;
            let open = (t * 3.6).min(1.);
            let (f1, f2, f3) = match syllable {
                Ti | Pi => (420. + 110. * open, 3150. + 300. * open, 4200.),
                Pu => (550. - 90. * open, 1640. - 450. * open, 3400.),
                To => (740., 1490. - 180. * open, 3550.),
                Ya => (460. + 670. * open, 3450. - 1450. * open, 3900.),
                Ha => (1050., 1880., 3650.),
            };
            let mut vowel = 0.;
            for k in 1..=12 {
                let h = k as f32;
                let hz = h * freq;
                let band = |center: f32, width: f32| 1. / (1. + ((hz - center) / width).powi(2));
                let amp = 0.15 / h
                    + 0.74 * band(f1, 255.)
                    + 0.39 * band(f2, 230.)
                    + 0.14 * band(f3, 315.);
                vowel += amp * (phase * h + 0.28 * h * h).sin();
            }
            let puff = match syllable {
                Ti | To => hiss * 0.13,
                Pu | Pi => noise * 0.15 + (TAU * seconds * 850.).sin() * 0.15,
                Ha => noise * 0.18,
                Ya => 0.,
            };
            let burst = envelope((seconds / onset).min(1.));
            let sample =
                (vowel * envelope(t) * (1. + noise * 0.052) + puff * burst) * volume * 8350.;
            pcm.extend_from_slice(&(sample as i16).to_le_bytes());
        }
        pcm.resize(pcm.len() + (pause * 22050 / 1000 * 2) as usize, 0);
    }
    // Faint early reflections soften each call on small speakers.
    let dry = pcm
        .chunks_exact(2)
        .map(|s| i16::from_le_bytes([s[0], s[1]]))
        .collect::<Vec<_>>();
    pcm.resize((dry.len() + 1403) * 2, 0);
    for (delay, gain) in [(367, 0.085), (589, 0.052), (929, 0.034), (1403, 0.016)] {
        for (out, &sample) in pcm[2 * delay..].chunks_exact_mut(2).zip(&dry) {
            let value = i16::from_le_bytes([out[0], out[1]]) + (gain * sample as f32) as i16;
            out.copy_from_slice(&value.to_le_bytes());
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
        Call::Peep,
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
        let end: u32 = call
            .sounds()
            .iter()
            .map(|(_, length, pause, _, _)| length + pause)
            .sum();
        assert_eq!(call.mouth(end as f32), 0.);
        assert_eq!(
            (w.len() - 44) / 2,
            call.sounds()
                .iter()
                .map(|(_, d, p, _, _)| (d * 22050 / 1000 + p * 22050 / 1000) as usize)
                .sum::<usize>()
                + 1403
        );
        assert_eq!(&w[8..12], b"WAVE");
    }
}
