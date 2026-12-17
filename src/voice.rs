use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Call {
    Curious,
    Peep,
    Chirp,
    Hop,
    Celebrate,
}

// Length and following pause in ms, four pitch landmarks in Hz, relative gain.
type Note = (u32, u32, [f32; 4], f32);
impl Call {
    fn sounds(self) -> &'static [Note] {
        match self {
            Self::Curious => &[
                (62, 38, [2260., 2580., 1910., 1550.], 0.51),
                (133, 0, [1490., 1840., 2040., 2930.], 0.76),
            ],
            Self::Peep => &[
                (111, 23, [1560., 2450., 1940., 1320.], 0.74),
                (46, 0, [1740., 1910., 1660., 1510.], 0.38),
            ],
            Self::Chirp => &[
                (78, 24, [1500., 2330., 2520., 1900.], 0.69),
                (123, 0, [1910., 3020., 2960., 2140.], 0.78),
            ],
            Self::Hop => &[
                (48, 17, [2610., 2810., 2010., 1650.], 0.57),
                (52, 24, [2750., 2960., 2170., 1880.], 0.62),
                (106, 0, [1600., 1850., 2650., 3120.], 0.75),
            ],
            Self::Celebrate => &[
                (89, 29, [1340., 2110., 2270., 1690.], 0.73),
                (102, 26, [1720., 2760., 2620., 1940.], 0.79),
                (43, 12, [2940., 3260., 2450., 2090.], 0.54),
                (39, 9, [3120., 3330., 2520., 2220.], 0.51),
                (124, 0, [2190., 3020., 2690., 1700.], 0.76),
            ],
        }
    }

    pub fn mouth(self, mut ms: f32) -> f32 {
        for &(duration, pause, _, volume) in self.sounds() {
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
    for &(duration, pause, pitch, volume) in call.sounds() {
        let frames = duration * 22050 / 1000;
        let mut phase = 0f32;
        for i in 0..frames {
            let t = i as f32 / (frames - 1) as f32;
            let seconds = i as f32 / 22050.;
            // Smooth the bends between pitch landmarks, then add a quick warble.
            let segment = ((3. * t) as usize).min(2);
            let x = 3. * t - segment as f32;
            let glide =
                pitch[segment] + (pitch[segment + 1] - pitch[segment]) * x * x * (3. - 2. * x);
            let trill = (TAU * seconds * (24. + 9. * t)).sin();
            let flutter = 0.012 * trill + 0.004 * (TAU * seconds * 53.).sin();
            phase += TAU * glide * 0.88 * (1. + flutter) / 22050.;
            let whistle = phase.sin() + 0.085 * (2. * phase).sin() + 0.025 * (3. * phase).sin();
            let sample = whistle * (1. + 0.085 * trill) * envelope(t) * volume * 6100.;
            pcm.extend_from_slice(&(sample as i16).to_le_bytes());
        }
        pcm.resize(pcm.len() + (pause * 22050 / 1000 * 2) as usize, 0);
    }
    // Faint early reflections soften the whistle on small speakers.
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
        assert_eq!(call.mouth(500.), 0.);
        assert_eq!(&w[8..12], b"WAVE");
    }
}
