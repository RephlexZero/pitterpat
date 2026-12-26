use crate::pet::Sound;
use crate::species::Species;
use std::f32::consts::TAU;

pub const RATE: u32 = 22_050;

pub fn speak(species: Species, sound: Sound) -> Vec<i16> {
    let base = species.blueprint().voice_hz;
    let (length, rise, fall, trill, breath) = match sound {
        Sound::Greet => (0.24, 0.35, 0.10, 0.0, 0.03),
        Sound::Play => (0.17, 0.55, 0.0, 0.0, 0.04),
        Sound::Happy => (0.70, 0.06, 0.05, 24.0, 0.10),
        Sound::Yawn => (0.62, 0.18, 0.42, 0.0, 0.12),
    };
    let calls: usize = match (species, sound) {
        (Species::Duck, Sound::Greet | Sound::Play) => 3,
        (Species::Frog | Species::Shiba, Sound::Play) => 2,
        _ => 1,
    };
    let rough = match species {
        Species::Duck => 0.75,
        Species::Frog => 0.6,
        Species::Shiba | Species::Panda => 0.35,
        _ => 0.12,
    };
    let mut out = Vec::new();
    let mut seed = 0x2545_F491u32;
    for call in 0..calls {
        let samples = (length / calls as f32 * RATE as f32) as usize;
        let mut phase = 0.0f32;
        let mut smooth = 0.0f32;
        for i in 0..samples {
            let t = i as f32 / samples as f32;
            let bend = 1.0 + rise * (t * 2.6).min(1.0) - (rise + fall) * ((t - 0.38) / 0.62).max(0.0);
            let wobble =
                1.0 + if trill > 0.0 { 0.03 * (i as f32 / RATE as f32 * trill * TAU).sin() } else { 0.0 };
            phase = (phase + base * bend * wobble * (1.0 - 0.06 * call as f32) / RATE as f32).fract();
            let tone =
                (phase * TAU).sin() + 0.42 * (phase * 2.0 * TAU).sin() + 0.18 * (phase * 3.0 * TAU).sin();
            let buzz = phase * 2.0 - 1.0;
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let hiss = seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
            let raw = tone * (1.0 - rough) * 0.6 + buzz * rough + hiss * breath;
            smooth += (raw - smooth) * 0.35;
            let gate =
                if trill > 0.0 { 0.55 + 0.45 * (i as f32 / RATE as f32 * trill * TAU).cos() } else { 1.0 };
            let envelope = (t * 14.0).min(1.0) * ((1.0 - t) * 3.5).min(1.0);
            out.push((smooth * envelope * gate * 9000.0).clamp(-32000.0, 32000.0) as i16);
        }
        out.extend(std::iter::repeat_n(0i16, RATE as usize / 40));
    }
    out
}

pub fn wav(samples: &[i16]) -> Vec<u8> {
    let bytes = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    for s in samples {
        out.extend(s.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_are_short_audible_and_never_clip() {
        for s in Species::ALL {
            for sound in [Sound::Greet, Sound::Play, Sound::Happy, Sound::Yawn] {
                let v = speak(s, sound);
                let peak = v.iter().map(|x| x.unsigned_abs()).max().unwrap();
                assert!((1500..32000).contains(&peak), "{} peak {peak}", s.id());
                assert!(v.len() < RATE as usize);
            }
        }
    }
}
