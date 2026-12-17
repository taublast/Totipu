use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Call {
    Curious,
    Peep,
    Chirp,
    Hop,
    Celebrate,
    Pluck(usize),
    Correct,
    Miss,
    Hint,
}

#[derive(Clone, Copy)]
enum Syllable {
    Ti,
    Pu,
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
            Self::Celebrate | Self::Pluck(_) | Self::Correct | Self::Miss | Self::Hint => &[],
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

// Resolve A–C♯–D over a warm D major chord. No mascot syllables on wins.
fn victory() -> Vec<u8> {
    const RATE: usize = 22050;
    let mut mix = vec![0f32; RATE * 9 / 10];
    for (ms, hz, gain) in [
        (0, 440., 0.95),
        (104, 554.37, 0.85),
        (222, 587.33, 1.),
        (222, 293.66, 0.6),
        (245, 739.99, 0.42),
        (269, 880., 0.37),
        (320, 1174.66, 0.22),
    ] {
        for (n, sample) in mix[ms * RATE / 1000..].iter_mut().enumerate() {
            let t = n as f32 / RATE as f32;
            let phase = TAU * hz * t;
            let tone = phase.sin() + 0.2 * (phase * 2.003).sin() * (-12. * t).exp();
            *sample += gain * tone * (1. - (-300. * t).exp()) * (-6.5 * t).exp();
        }
    }
    let mut pcm = Vec::with_capacity(mix.len() * 2);
    for (i, sample) in mix.iter().enumerate() {
        let fade = ((mix.len() - 1 - i) as f32 / 1600.).min(1.);
        pcm.extend_from_slice(&((sample * fade * 4100.) as i16).to_le_bytes());
    }
    wav(pcm)
}

// Short mallet tones share the reveal chime's D-major tuning.
fn bells(ms: usize, notes: &[(usize, f32, f32)], decay: f32) -> Vec<u8> {
    const RATE: usize = 22050;
    let mut mix = vec![0f32; RATE * ms / 1000];
    for &(offset, hz, gain) in notes {
        for (n, sample) in mix[offset * RATE / 1000..].iter_mut().enumerate() {
            let t = n as f32 / RATE as f32;
            let phase = TAU * hz * t;
            let body = phase.sin() + 0.2 * (2.01 * phase).sin() * (-32. * t).exp();
            *sample += gain * body * (1. - (-560. * t).exp()) * (-decay * t).exp();
        }
    }
    let mut pcm = Vec::with_capacity(mix.len() * 2);
    for (i, v) in mix.iter().enumerate() {
        let fade = ((mix.len() - 1 - i) as f32 / 550.).min(1.);
        pcm.extend_from_slice(&((v * fade * 5800.) as i16).to_le_bytes());
    }
    wav(pcm)
}

fn phrase(call: Call) -> Vec<u8> {
    match call {
        Call::Celebrate => return victory(),
        Call::Pluck(index) => {
            let scale = [587.33, 739.99, 880., 987.77, 1108.73, 1174.66, 1479.98];
            return bells(145, &[(0, scale[index.min(6)], 0.53)], 24.);
        }
        Call::Correct => {
            return bells(
                430,
                &[(0, 739.99, 0.85), (90, 1108.73, 0.75), (93, 554.37, 0.35)],
                10.,
            );
        }
        Call::Hint => {
            return bells(
                480,
                &[(0, 880., 0.62), (58, 1318.51, 0.48), (122, 1760., 0.39)],
                11.,
            );
        }
        Call::Miss => return bells(170, &[(0, 293.66, 0.65), (55, 220., 0.45)], 25.),
        _ => {}
    }
    let mut pcm = Vec::new();
    let mut seed = 729u32;
    let mut previous = 0.;
    for &(syllable, duration, pause, pitch, volume) in call.sounds() {
        let frames = duration * 22050 / 1000;
        let mut phase = 0f32;
        let onset = match syllable {
            Ti => 0.026,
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
                Ti => hiss * 0.13,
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
    wav(pcm)
}

// One offline mix keeps overlapping glass tones in time with wheel animation.
fn shimmer(count: usize) -> Vec<u8> {
    const RATE: usize = 22050;
    let samples = |ms: usize| ms * RATE / 1000;
    let offset = |i: usize| samples(i * crate::LETTER_INTERVAL_MS as usize);
    let mut mix = vec![0f32; offset(count.saturating_sub(1)) + samples(615)];
    // Major pentatonic, with a brighter octave answering the last bell.
    let pitches = [587.33, 739.99, 880., 1108.73, 1318.51, 1479.98, 1760.];
    for i in 0..count {
        let freq = pitches[i % pitches.len()];
        for (n, sample) in mix[offset(i)..].iter_mut().enumerate() {
            let t = n as f32 / RATE as f32;
            let phase = TAU * freq * t;
            let attack = 1. - (-t * 520.).exp();
            let body = (phase.sin() + 0.30 * (phase * 1.006).sin()) * (-t * 8.8).exp();
            let glass =
                (0.36 * (2.01 * phase).sin() + 0.14 * (3.97 * phase).sin()) * (-t * 20.).exp();
            *sample += attack * (body + glass) * (1. - 0.055 * i as f32);
        }
    }
    let last = offset(count.saturating_sub(1));
    for (delay, frequency) in [(38, 2349.32), (92, 2959.96), (154, 3520.)] {
        for (n, sample) in mix[last + samples(delay)..].iter_mut().enumerate() {
            let t = n as f32 / RATE as f32;
            *sample +=
                0.23 * (1. - (-t * 235.).exp()) * (-t * 10.).exp() * (TAU * frequency * t).sin();
        }
    }
    let len = mix.len();
    let mut pcm = Vec::with_capacity(2 * len);
    for (n, v) in mix.into_iter().enumerate() {
        let fade = ((len - 1 - n) as f32 / samples(55) as f32).min(1.);
        pcm.extend_from_slice(&((v * fade * 3400.) as i16).to_le_bytes());
    }
    wav(pcm)
}

fn wav(pcm: Vec<u8>) -> Vec<u8> {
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
// Every platform plays through drawnui-audio, on one channel: a chime cuts whatever plays,
// a voice call waits for nothing and is skipped while another voice call is still playing.
#[cfg(not(test))]
mod out {
    use drawnui_audio::{Audio, Layout, Note, Sample};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    struct Out {
        audio: Option<Audio>,
        voice_until: Option<Instant>,
    }
    static OUT: Mutex<Out> = Mutex::new(Out {
        audio: None,
        voice_until: None,
    });

    /// Opens the output at start, as DrawnCPC does: the browser's first tap then unlocks it
    /// (iOS Safari keeps a context opened later, outside that tap, silent).
    pub fn open() {
        if let Ok(mut out) = OUT.lock() {
            if out.audio.is_none() {
                out.audio = Audio::open().ok();
            }
        }
    }

    pub fn play(is_chime: bool, wav: &[u8]) {
        let Ok(mut out) = OUT.lock() else { return };
        let now = Instant::now();
        if !is_chime && out.voice_until.is_some_and(|until| now < until) {
            return;
        }
        if out.audio.is_none() {
            out.audio = Audio::open().ok();
        }
        let Some(audio) = &out.audio else { return };
        // 16-bit mono PCM after the 44-byte WAV header.
        let frames: Vec<f32> = wav[44..]
            .chunks_exact(2)
            .map(|s| i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.)
            .collect();
        let length = Duration::from_secs_f32(frames.len() as f32 / 22050.);
        audio.channel(0).play(
            &Sample::from_frames(frames, Layout::Mono, 22050),
            Note::default(),
        );
        out.voice_until = (!is_chime).then(|| now + length);
    }
}
#[cfg(not(test))]
pub fn play(kind: Call) {
    out::play(kind.sounds().is_empty(), &phrase(kind));
}
#[cfg(not(test))]
pub fn sparkle(count: usize) {
    out::play(true, &shimmer(count));
}
#[cfg(not(test))]
pub use out::open;
#[cfg(test)]
pub fn open() {}
#[cfg(test)]
pub fn play(_: Call) {}
#[cfg(test)]
pub fn sparkle(_: usize) {}
#[test]
fn ui_buffers() {
    use Call::*;
    for (i, kind) in (0..7).map(Pluck).chain([Correct, Miss, Hint]).enumerate() {
        let w = phrase(kind);
        assert_eq!(kind.mouth(30.), 0.);
        assert_eq!(&w[w.len() - 2..], &[0, 0]);
        let peak = w[44..]
            .chunks_exact(2)
            .map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs())
            .max()
            .unwrap();
        assert!((1700..9500).contains(&peak));
        if let Some(folder) = std::env::var_os("TOTIPU_PREVIEW") {
            std::fs::write(
                std::path::PathBuf::from(folder).join(format!("UI-{i}.wav")),
                w,
            )
            .unwrap();
        }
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
        if call == Call::Celebrate {
            assert_eq!((w.len() - 44) / 2, 22050 * 9 / 10);
            assert_eq!(call.mouth(100.), 0.);
            continue;
        }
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

#[test]
fn sparkle_buffers() {
    for count in 3..=7 {
        let w = shimmer(count);
        let peak = w[44..]
            .chunks_exact(2)
            .map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs())
            .max()
            .unwrap();
        assert!((4000..16000).contains(&peak));
        assert_eq!(&w[w.len() - 2..], &[0, 0]);
        assert_eq!(
            w.len(),
            44 + 2
                * ((count - 1) * crate::LETTER_INTERVAL_MS as usize * 22050 / 1000
                    + 615 * 22050 / 1000)
        );
        if let Some(folder) = std::env::var_os("TOTIPU_PREVIEW") {
            std::fs::write(
                std::path::PathBuf::from(folder).join(format!("Sparkle-{count}.wav")),
                w,
            )
            .unwrap();
        }
    }
}
