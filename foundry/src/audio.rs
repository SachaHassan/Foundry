//! Audio : toute la musique et tous les bruitages sont synthétisés au lancement
//! (aucun fichier à distribuer). On génère des WAV en mémoire puis on les charge.

use crate::persist::Settings;
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound};
use std::f32::consts::PI;

const RATE: u32 = 22_050;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Click,
    Open,
    Place,
    Remove,
    Mine,
    Error,
    Craft,
    Research,
}

impl Sfx {
    pub const ALL: [Sfx; 8] = [
        Sfx::Click,
        Sfx::Open,
        Sfx::Place,
        Sfx::Remove,
        Sfx::Mine,
        Sfx::Error,
        Sfx::Craft,
        Sfx::Research,
    ];
}

pub struct Audio {
    music: Option<Sound>,
    effects: Vec<Option<Sound>>,
    music_volume: f32,
    sfx_volume: f32,
    music_started: bool,
}

impl Audio {
    /// Si le périphérique audio est indisponible, le jeu fonctionne simplement en silence.
    pub async fn load() -> Self {
        let music = load_sound_from_bytes(&to_wav(&music_samples())).await.ok();
        let mut effects = Vec::new();
        for sfx in Sfx::ALL {
            effects.push(load_sound_from_bytes(&to_wav(&effect_samples(sfx))).await.ok());
        }
        Self { music, effects, music_volume: 0.5, sfx_volume: 0.7, music_started: false }
    }

    pub fn apply(&mut self, settings: &Settings) {
        self.music_volume = settings.music;
        self.sfx_volume = settings.sfx;
        if let Some(music) = &self.music {
            set_sound_volume(music, self.music_volume);
        }
    }

    pub fn start_music(&mut self) {
        if self.music_started {
            return;
        }
        if let Some(music) = &self.music {
            play_sound(music, PlaySoundParams { looped: true, volume: self.music_volume });
            self.music_started = true;
        }
    }

    pub fn play(&self, sfx: Sfx) {
        if let Some(Some(sound)) = self.effects.get(sfx as usize) {
            play_sound(sound, PlaySoundParams { looped: false, volume: self.sfx_volume });
        }
    }
}

// ------------------------------------------------------------------ Synthèse

fn sine(freq: f32, t: f32) -> f32 {
    (2.0 * PI * freq * t).sin()
}

/// Bruit blanc déterministe selon l'instant (pas de dépendance à un RNG).
fn noise(t: f32) -> f32 {
    let mut x = ((t * RATE as f32) as u32).wrapping_mul(2_654_435_761);
    x ^= x >> 15;
    x = x.wrapping_mul(2_246_822_519);
    x ^= x >> 13;
    x as f32 / u32::MAX as f32 * 2.0 - 1.0
}

fn midi(note: i32) -> f32 {
    440.0 * 2f32.powf((note as f32 - 69.0) / 12.0)
}

fn render(duration: f32, f: impl Fn(f32) -> f32) -> Vec<f32> {
    let n = (duration * RATE as f32) as usize;
    (0..n).map(|i| f(i as f32 / RATE as f32)).collect()
}

fn effect_samples(sfx: Sfx) -> Vec<f32> {
    match sfx {
        Sfx::Click => render(0.06, |t| sine(1400.0, t) * (-t * 60.0).exp() * 0.5),
        Sfx::Open => render(0.12, |t| sine(700.0 + 900.0 * t, t) * (-t * 22.0).exp() * 0.45),
        Sfx::Place => render(0.16, |t| {
            sine(120.0, t) * (-t * 26.0).exp() * 0.8 + noise(t) * (-t * 70.0).exp() * 0.3
        }),
        Sfx::Remove => render(0.18, |t| {
            sine(420.0 - 900.0 * t, t) * (-t * 14.0).exp() * 0.5 + noise(t) * (-t * 40.0).exp() * 0.2
        }),
        Sfx::Mine => render(0.09, |t| {
            noise(t) * (-t * 55.0).exp() * 0.45 + sine(260.0, t) * (-t * 40.0).exp() * 0.3
        }),
        Sfx::Error => render(0.2, |t| {
            let square = if sine(110.0, t) > 0.0 { 1.0 } else { -1.0 };
            square * 0.2 * (1.0 - t / 0.2).max(0.0)
        }),
        Sfx::Craft => render(0.2, |t| {
            let (freq, local) = if t < 0.08 { (660.0, t) } else { (880.0, t - 0.08) };
            sine(freq, local) * (-local * 25.0).exp() * 0.4
        }),
        Sfx::Research => render(0.7, |t| {
            const NOTES: [f32; 4] = [523.25, 659.25, 783.99, 1046.5];
            let k = ((t / 0.11) as usize).min(3);
            let local = t - k as f32 * 0.11;
            sine(NOTES[k], local) * (-local * 8.0).exp() * 0.45
                + sine(NOTES[k] * 2.0, local) * (-local * 12.0).exp() * 0.15
        }),
    }
}

/// Boucle d'ambiance de 24 s : nappe d'accords (La mineur, Fa, Do, Sol) + arpèges doux.
/// Les enveloppes tombent à zéro aux jointures : la boucle est sans clic.
fn music_samples() -> Vec<f32> {
    const SEG: f32 = 6.0;
    const CHORDS: [[i32; 4]; 4] = [[45, 57, 60, 64], [41, 57, 60, 65], [48, 55, 60, 64], [43, 55, 59, 62]];
    const ARP: [usize; 7] = [0, 2, 3, 1, 3, 2, 1];

    let total = (SEG * 4.0 * RATE as f32) as usize;
    let mut out = vec![0.0_f32; total];

    for (ci, chord) in CHORDS.iter().enumerate() {
        let start = (ci as f32 * SEG * RATE as f32) as usize;
        let len = (SEG * RATE as f32) as usize;

        // Nappe
        for i in 0..len {
            let t = i as f32 / RATE as f32;
            let env = (PI * t / SEG).sin().powi(2);
            let mut s = 0.0;
            for &note in chord {
                let f = midi(note);
                s += sine(f, t) * 0.5 + sine(f * 1.004, t) * 0.3;
            }
            if start + i < total {
                out[start + i] += s * env * 0.06;
            }
        }

        // Basse + arpèges (notes pincées)
        let mut pluck = |t0: f32, freq: f32, gain: f32| {
            let begin = start + (t0 * RATE as f32) as usize;
            for i in 0..(1.6 * RATE as f32) as usize {
                let t = i as f32 / RATE as f32;
                let v = sine(freq, t) * (-t * 3.5).exp() * gain + sine(freq * 2.0, t) * (-t * 6.0).exp() * gain * 0.3;
                if begin + i < total {
                    out[begin + i] += v;
                }
            }
        };
        pluck(0.0, midi(chord[0] - 12), 0.22);
        for (k, &idx) in ARP.iter().enumerate() {
            let t0 = 0.3 + k as f32 * 0.75;
            if t0 > SEG - 1.2 {
                break;
            }
            pluck(t0, midi(chord[idx] + 12), 0.16);
        }
    }
    out
}

fn to_wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + samples.len() * 2);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVE");
    b.extend_from_slice(b"fmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&RATE.to_le_bytes());
    b.extend_from_slice(&(RATE * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        b.extend_from_slice(&v.to_le_bytes());
    }
    b
}
