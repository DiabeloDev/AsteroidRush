use bevy::prelude::*;

fn wav_bytes(pcm: &[i16], rate: u32) -> AudioSource {
    let data_len = (pcm.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + pcm.len() * 2);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for s in pcm {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    AudioSource { bytes: wav.into() }
}

pub(crate) fn make_sfx(f0: f32, f1: f32, secs: f32, volume: f32, noise: f32) -> AudioSource {
    let rate = 22050u32;
    let n = (rate as f32 * secs) as usize;
    let mut phase = 0.0f32;
    let mut seed = 7u32;
    let pcm: Vec<i16> = (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            phase += std::f32::consts::TAU * (f0 + (f1 - f0) * t) / rate as f32;
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let nz = ((seed >> 16) as f32 / 32768.0) - 1.0;
            let tone = if phase.sin() >= 0.0 { 1.0 } else { -1.0 };
            let v = (tone * (1.0 - noise) + nz * noise) * (1.0 - t).powi(2) * volume;
            (v * i16::MAX as f32) as i16
        })
        .collect();
    wav_bytes(&pcm, rate)
}

pub(crate) fn make_music() -> AudioSource {
    let rate = 22050u32;
    let note = 0.16f32;
    let chords: [[f32; 4]; 4] = [
        [220.0, 261.63, 329.63, 440.0],
        [174.61, 220.0, 261.63, 349.23],
        [261.63, 329.63, 392.0, 523.25],
        [196.0, 246.94, 293.66, 392.0],
    ];
    let per = (rate as f32 * note) as usize;
    let mut pcm = Vec::new();
    for chord in chords {
        for _ in 0..2 {
            for f in chord {
                let mut ph = 0.0f32;
                for i in 0..per {
                    let t = i as f32 / per as f32;
                    ph += f / rate as f32;
                    let sq = if ph.fract() < 0.5 { 1.0 } else { -1.0 };
                    let env = (1.0 - t).powf(1.5) * 0.9 + 0.1;
                    pcm.push((sq * env * 0.10 * i16::MAX as f32) as i16);
                }
            }
        }
    }
    wav_bytes(&pcm, rate)
}

#[derive(Clone, Copy)]
pub(crate) enum Sound {
    Dodge,
    Hit,
    Start,
    Near,
    Pickup,
    PowerUp,
    ShieldBreak,
    Warning,
    Shatter,
}
