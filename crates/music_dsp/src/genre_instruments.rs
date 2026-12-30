//! `genre_instruments`: Universal Multi-Genre Pure-Rust Instrument & Chord Synthesizer.
//!
//! Renders authentic, key-locked, BPM-locked, genre-matched discrete instrument stems
//! (`bass`, `guitar`, `keys_synths`, `ambience_fx`) for Pop/Synthpop, Electronic/EDM/House,
//! Hip-Hop/Boom-Bap/Trap, Rock/Blues/Metal, Jazz/Soul/R&B, Afrobeats/Amapiano/Highlife,
//! Gospel/Cinematic/Orchestral, Folk/Country/Acoustic, and 1977 Roots Reggae/Dub.

use std::f32::consts::PI;

use crate::groove_synth::{DubSubBass, HammondOrganBubble};
use crate::guitar_wah::synthesize_reggae_skank_track;
use crate::mixer_dsp::SrBiquad;
use crate::wav::AudioBuffer;

/// Discrete instrument stems produced for any genre so the DAW mixer has genuine isolation.
#[derive(Debug, Clone)]
pub struct GenreInstrumentStems {
    pub bass: AudioBuffer,
    pub guitar: AudioBuffer,
    pub keys_synths: AudioBuffer,
    pub ambience_fx: AudioBuffer,
    pub combined_bed: AudioBuffer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenreSynthFamily {
    RootsReggaeDub,
    PopSynthElectronic,
    HipHopTrap,
    RockBluesMetal,
    JazzSoulRnb,
    AfrobeatsAmapiano,
    FolkAcousticCountry,
    GospelCinematic,
}

pub fn classify_genre_family(genre: &str, style_prompt: &str) -> GenreSynthFamily {
    let combined = format!("{} {}", genre, style_prompt).to_ascii_lowercase();
    if combined.contains("reggae")
        || combined.contains("dub")
        || combined.contains("rocksteady")
        || combined.contains("nyabinghi")
        || combined.contains("skank")
    {
        GenreSynthFamily::RootsReggaeDub
    } else if combined.contains("amapiano")
        || combined.contains("afrobeat")
        || combined.contains("highlife")
    {
        GenreSynthFamily::AfrobeatsAmapiano
    } else if combined.contains("trap")
        || combined.contains("boom-bap")
        || combined.contains("boom bap")
        || combined.contains("hip-hop")
        || combined.contains("hip hop")
        || combined.contains("drill")
        || combined.contains("rap")
    {
        GenreSynthFamily::HipHopTrap
    } else if combined.contains("rock")
        || combined.contains("metal")
        || combined.contains("blues")
        || combined.contains("punk")
    {
        GenreSynthFamily::RockBluesMetal
    } else if combined.contains("jazz")
        || combined.contains("bebop")
        || combined.contains("bossa")
        || combined.contains("soul")
        || combined.contains("r&b")
        || combined.contains("rnb")
    {
        GenreSynthFamily::JazzSoulRnb
    } else if combined.contains("gospel")
        || combined.contains("cinematic")
        || combined.contains("orchestral")
        || combined.contains("symphonic")
        || combined.contains("classical")
    {
        GenreSynthFamily::GospelCinematic
    } else if combined.contains("folk")
        || combined.contains("country")
        || combined.contains("americana")
        || combined.contains("acoustic")
    {
        GenreSynthFamily::FolkAcousticCountry
    } else {
        GenreSynthFamily::PopSynthElectronic
    }
}

/// Converts semitone offset relative to root into Hz.
#[inline]
fn semitone_hz(root_hz: f32, semitones: f32) -> f32 {
    root_hz * 2.0f32.powf(semitones / 12.0)
}

/// Returns 4-bar chord progression (each chord as semitone intervals above root_hz).
fn progression_for(family: GenreSynthFamily, is_minor: bool) -> [[f32; 4]; 4] {
    if is_minor {
        match family {
            GenreSynthFamily::JazzSoulRnb => [
                [0.0, 3.0, 7.0, 10.0],  // i7
                [5.0, 8.0, 12.0, 15.0], // iv7
                [7.0, 10.0, 14.0, 17.0],// v7
                [3.0, 7.0, 10.0, 14.0], // bIII maj7
            ],
            GenreSynthFamily::HipHopTrap => [
                [0.0, 3.0, 7.0, 12.0],  // i
                [0.0, 3.0, 7.0, 10.0],  // i7
                [8.0, 12.0, 15.0, 19.0],// bVI
                [7.0, 10.0, 14.0, 19.0],// v
            ],
            _ => [
                [0.0, 3.0, 7.0, 12.0],  // i
                [8.0, 12.0, 15.0, 19.0],// bVI
                [3.0, 7.0, 10.0, 15.0], // bIII
                [10.0, 14.0, 17.0, 22.0],// bVII
            ],
        }
    } else {
        match family {
            GenreSynthFamily::JazzSoulRnb => [
                [2.0, 5.0, 9.0, 12.0],  // ii7
                [7.0, 11.0, 14.0, 17.0],// V7
                [0.0, 4.0, 7.0, 11.0],  // Imaj7
                [9.0, 12.0, 16.0, 19.0],// vi7
            ],
            GenreSynthFamily::RockBluesMetal => [
                [0.0, 7.0, 12.0, 16.0], // I5
                [5.0, 12.0, 17.0, 21.0],// IV5
                [7.0, 14.0, 19.0, 23.0],// V5
                [0.0, 7.0, 12.0, 16.0], // I5
            ],
            _ => [
                [0.0, 4.0, 7.0, 12.0],  // I
                [7.0, 11.0, 14.0, 19.0],// V
                [9.0, 12.0, 16.0, 21.0],// vi
                [5.0, 9.0, 12.0, 17.0], // IV
            ],
        }
    }
}

/// Renders genre-matched, key-locked, BPM-locked isolated instrument stems plus blended bed.
pub fn render_genre_instrument_stems(
    genre: &str,
    style_prompt: &str,
    key_signature: &str,
    root_hz: f32,
    bpm: u32,
    duration_secs: f32,
    sample_rate: u32,
) -> GenreInstrumentStems {
    let family = classify_genre_family(genre, style_prompt);
    let sr = sample_rate.max(8000);
    let srf = sr as f32;
    let clamped_bpm = bpm.clamp(40, 220);

    // Keep authentic flagship 1977 Roots Reggae / Dub synthesis intact
    if family == GenreSynthFamily::RootsReggaeDub {
        let bass = DubSubBass::new(sr).synthesize(duration_secs, clamped_bpm);
        let keys_synths = HammondOrganBubble::new(sr).synthesize(duration_secs, clamped_bpm, root_hz);
        let guitar = synthesize_reggae_skank_track(duration_secs, sr, clamped_bpm);
        let frames = bass.frame_count().min(keys_synths.frame_count()).min(guitar.frame_count());
        let mut ambience_fx = AudioBuffer::new(sr, 2, duration_secs);
        let mut combined_bed = AudioBuffer::new(sr, 2, duration_secs);
        for f in 0..frames {
            let bl = bass.samples[f * 2];
            let br = bass.samples[f * 2 + 1];
            let kl = keys_synths.samples[f * 2];
            let kr = keys_synths.samples[f * 2 + 1];
            let gl = guitar.samples[f * 2];
            let gr = guitar.samples[f * 2 + 1];
            let side = (kl - kr) * 0.45 + (gl - gr) * 0.35;
            ambience_fx.samples[f * 2] = side.clamp(-0.9, 0.9);
            ambience_fx.samples[f * 2 + 1] = (-side).clamp(-0.9, 0.9);
            combined_bed.samples[f * 2] = (bl * 0.48 + kl * 0.30 + gl * 0.28).tanh() * 0.92;
            combined_bed.samples[f * 2 + 1] = (br * 0.48 + kr * 0.30 + gr * 0.28).tanh() * 0.92;
        }
        return GenreInstrumentStems {
            bass,
            guitar,
            keys_synths,
            ambience_fx,
            combined_bed,
        };
    }

    let is_minor = key_signature.to_ascii_lowercase().contains("minor")
        || key_signature.to_ascii_lowercase().contains("blues")
        || key_signature.to_ascii_lowercase().contains("dorian");
    let prog = progression_for(family, is_minor);

    let mut bass = AudioBuffer::new(sr, 2, duration_secs);
    let mut guitar = AudioBuffer::new(sr, 2, duration_secs);
    let mut keys_synths = AudioBuffer::new(sr, 2, duration_secs);
    let mut ambience_fx = AudioBuffer::new(sr, 2, duration_secs);
    let mut combined_bed = AudioBuffer::new(sr, 2, duration_secs);

    let frames = bass.frame_count();
    let beat_secs = 60.0 / clamped_bpm as f32;
    let bar_secs = beat_secs * 4.0;
    // Sub/bass octave rooted cleanly in 44-88 Hz sub-bass pocket so every key has deep foundation
    let mut bass_root = root_hz.max(44.0);
    while bass_root > 88.0 {
        bass_root *= 0.5;
    }
    while bass_root < 44.0 {
        bass_root *= 2.0;
    }
    let chord_root = bass_root * 4.0; // Mid-register C4..B4 range

    let mut bass_phase = 0.0f32;
    let mut bass_harm_phase = 0.0f32;
    let mut key_phases = [0.0f32; 4];
    let mut detune_phases = [0.0f32; 4];
    let mut gtr_phases = [0.0f32; 4];
    let mut pad_phases = [0.0f32; 4];

    let mut bass_lp = SrBiquad::lowpass(
        match family {
            GenreSynthFamily::HipHopTrap | GenreSynthFamily::AfrobeatsAmapiano => 240.0,
            GenreSynthFamily::RockBluesMetal => 560.0,
            _ => 360.0,
        },
        0.82,
        srf,
    );
    let mut keys_lp = SrBiquad::lowpass(
        match family {
            GenreSynthFamily::PopSynthElectronic => 5600.0,
            GenreSynthFamily::JazzSoulRnb => 2600.0,
            GenreSynthFamily::GospelCinematic => 3800.0,
            _ => 3200.0,
        },
        0.75,
        srf,
    );
    let mut gtr_lp = SrBiquad::lowpass(
        match family {
            GenreSynthFamily::RockBluesMetal => 3400.0,
            GenreSynthFamily::FolkAcousticCountry => 4500.0,
            _ => 4200.0,
        },
        0.8,
        srf,
    );
    let mut pad_lp = SrBiquad::lowpass(2200.0, 0.707, srf);

    for f in 0..frames {
        let t = f as f32 / srf;
        let bar_idx = (t / bar_secs).floor() as usize;
        let bar_pos = (t % bar_secs) / bar_secs; // 0.0..1.0 within bar
        let beat_pos = (t % beat_secs) / beat_secs; // 0.0..1.0 within beat
        let eighth_pos = (t % (beat_secs * 0.5)) / (beat_secs * 0.5);
        let sixteenth_pos = (t % (beat_secs * 0.25)) / (beat_secs * 0.25);
        let sixteenth_idx = ((t / (beat_secs * 0.25)).floor() as usize) % 16;

        let chord = prog[bar_idx % prog.len()];

        // 1. Genre-specific Bassline
        let bass_semi = match family {
            GenreSynthFamily::JazzSoulRnb => {
                // Walking bass quarter notes
                let walk_step = ((bar_pos * 4.0).floor() as usize) % 4;
                chord[walk_step]
            }
            GenreSynthFamily::AfrobeatsAmapiano => {
                // Syncopated 3:2 tresillo octave bounce
                if sixteenth_idx == 6 || sixteenth_idx == 12 {
                    chord[0] + 12.0
                } else {
                    chord[0]
                }
            }
            _ => chord[0],
        };
        let mut bass_hz = semitone_hz(bass_root, bass_semi);
        // 808 slide glide on Hip-Hop/Trap
        if family == GenreSynthFamily::HipHopTrap && bar_pos > 0.75 {
            bass_hz *= 1.0 + (bar_pos - 0.75) * 0.45;
        }
        bass_phase = (bass_phase + 2.0 * PI * bass_hz / srf) % (2.0 * PI);
        bass_harm_phase = (bass_harm_phase + 2.0 * PI * (bass_hz * 2.0) / srf) % (2.0 * PI);

        let bass_env = match family {
            GenreSynthFamily::PopSynthElectronic => {
                // Pumping 4-on-the-floor sidechain duck on downbeat with deep continuous sub body
                let duck = (beat_pos * 5.5).clamp(0.24, 1.0);
                let pulse = (-eighth_pos * 2.1).exp();
                (0.64 + 0.36 * pulse) * duck
            }
            GenreSynthFamily::HipHopTrap => {
                // Sustained 808 boom on beat 1 & beat 2.5
                let hit_env = if bar_pos < 0.5 {
                    (-bar_pos * 3.8).exp()
                } else {
                    (-((bar_pos - 0.5) * 4.5)).exp()
                };
                hit_env.clamp(0.08, 1.0)
            }
            GenreSynthFamily::AfrobeatsAmapiano => {
                // Percussive log-drum / tresillo envelope
                let hit = matches!(sixteenth_idx, 0 | 3 | 6 | 10 | 12);
                if hit { (-sixteenth_pos * 4.2).exp() } else { 0.12 }
            }
            GenreSynthFamily::RockBluesMetal => {
                // Driving picked 8th notes
                0.42 + 0.58 * (-eighth_pos * 3.0).exp()
            }
            _ => (-beat_pos * 2.4).exp().max(0.22),
        };

        let bass_raw = match family {
            GenreSynthFamily::RockBluesMetal => {
                (bass_phase.sin() * 0.72 + bass_harm_phase.sin() * 0.38 + (bass_phase * 3.0).sin() * 0.16).tanh()
            }
            GenreSynthFamily::PopSynthElectronic => {
                // Deep pure sub fundamental (44-88 Hz) + warm octave-up synth punch
                let saw = (bass_harm_phase / PI) - 1.0;
                (bass_phase.sin() * 0.82 + bass_harm_phase.sin() * 0.28 + saw * 0.24).tanh()
            }
            _ => (bass_phase.sin() * 0.88 + bass_harm_phase.sin() * 0.26).tanh(),
        };
        let b_filt = bass_lp.process(0, bass_raw * bass_env * 0.78);
        bass.samples[f * 2] = b_filt;
        bass.samples[f * 2 + 1] = b_filt;

        // 2. Genre-specific Keys / Synths / Rhodes / Piano / Strings
        let mut keys_l = 0.0f32;
        let mut keys_r = 0.0f32;
        let key_env = match family {
            GenreSynthFamily::PopSynthElectronic => {
                let sidechain = (beat_pos * 4.5).clamp(0.25, 1.0);
                (0.55 + 0.45 * (-beat_pos * 2.0).exp()) * sidechain
            }
            GenreSynthFamily::JazzSoulRnb => {
                // Warm Rhodes chord comping on beats 1 and 2.5
                if bar_pos < 0.62 {
                    (-bar_pos * 2.2).exp()
                } else {
                    (-((bar_pos - 0.62) * 3.5)).exp()
                }
            }
            GenreSynthFamily::AfrobeatsAmapiano => {
                // Bright syncopated marimba/Rhodes stabs
                if matches!(sixteenth_idx, 0 | 3 | 6 | 8 | 11 | 14) {
                    (-sixteenth_pos * 4.5).exp()
                } else {
                    0.12
                }
            }
            GenreSynthFamily::GospelCinematic => {
                // Rich sustained grand piano & cathedral swell
                (0.45 + 0.55 * (bar_pos * PI).sin()).clamp(0.2, 1.0)
            }
            _ => (-beat_pos * 2.2).exp().max(0.20),
        };

        for (n_idx, &semi) in chord.iter().enumerate() {
            let hz = semitone_hz(chord_root, semi);
            key_phases[n_idx] = (key_phases[n_idx] + 2.0 * PI * hz / srf) % (2.0 * PI);
            detune_phases[n_idx] = (detune_phases[n_idx] + 2.0 * PI * (hz * 1.0045) / srf) % (2.0 * PI);
            let p = key_phases[n_idx];
            let dp = detune_phases[n_idx];
            let voice = match family {
                GenreSynthFamily::PopSynthElectronic => {
                    let s1 = (p / PI) - 1.0;
                    let s2 = (dp / PI) - 1.0;
                    (s1 + s2) * 0.22
                }
                GenreSynthFamily::JazzSoulRnb => {
                    // Warm Rhodes bell + sine body
                    p.sin() * 0.65 + (p * 2.0).sin() * 0.18 + (p * 3.0).sin() * 0.08 * (-beat_pos * 6.0).exp()
                }
                GenreSynthFamily::GospelCinematic => {
                    p.sin() * 0.55 + dp.sin() * 0.30 + (p * 2.0).sin() * 0.15
                }
                _ => p.sin() * 0.60 + (p * 2.0).sin() * 0.22 + dp.sin() * 0.18,
            };
            let pan_w = if n_idx % 2 == 0 { 0.62 } else { 0.38 };
            keys_l += voice * pan_w;
            keys_r += voice * (1.0 - pan_w);
        }
        let kl = keys_lp.process(0, keys_l * key_env * 0.24);
        let kr = keys_lp.process(1, keys_r * key_env * 0.24);
        keys_synths.samples[f * 2] = kl;
        keys_synths.samples[f * 2 + 1] = kr;

        // 3. Genre-specific Guitar / Pluck / Arp Layer
        let mut g_l = 0.0f32;
        let mut g_r = 0.0f32;
        let active_arp_idx = sixteenth_idx % chord.len();
        for (n_idx, &semi) in chord.iter().enumerate() {
            let octave_mul = if family == GenreSynthFamily::PopSynthElectronic { 2.0 } else { 1.0 };
            let hz = semitone_hz(chord_root * octave_mul, semi);
            gtr_phases[n_idx] = (gtr_phases[n_idx] + 2.0 * PI * hz / srf) % (2.0 * PI);
            let p = gtr_phases[n_idx];
            let pluck = match family {
                GenreSynthFamily::PopSynthElectronic => {
                    // Shimmering 16th-note arpeggio pluck
                    if n_idx == active_arp_idx {
                        ((p / PI) - 1.0) * 0.45 * (-sixteenth_pos * 6.5).exp()
                    } else {
                        0.0
                    }
                }
                GenreSynthFamily::RockBluesMetal => {
                    // Overdriven crunch power chord rhythm
                    let drive = ((p.sin() + (p * 2.0).sin() * 0.5 + (p * 3.0).sin() * 0.25) * 2.4).tanh();
                    let strum_env = 0.35 + 0.65 * (-eighth_pos * 3.5).exp();
                    drive * strum_env * 0.28
                }
                GenreSynthFamily::FolkAcousticCountry => {
                    // Warm acoustic strum on 1, 2-and, 3, 4-and
                    let strum = (-eighth_pos * 4.8).exp();
                    (p.sin() * 0.6 + (p * 2.0).sin() * 0.25 + (p * 3.0).sin() * 0.12) * strum * 0.28
                }
                GenreSynthFamily::AfrobeatsAmapiano => {
                    // Highlife muted interlocking clean guitar plucks
                    if n_idx == active_arp_idx && matches!(sixteenth_idx, 0 | 2 | 5 | 8 | 11 | 14) {
                        (p.sin() * 0.7 + (p * 2.0).sin() * 0.3) * (-sixteenth_pos * 8.0).exp() * 0.38
                    } else {
                        0.0
                    }
                }
                _ => {
                    if n_idx == active_arp_idx {
                        (p.sin() * 0.75 + (p * 2.0).sin() * 0.25) * (-eighth_pos * 5.0).exp() * 0.25
                    } else {
                        0.0
                    }
                }
            };
            let lr_bias = if n_idx % 2 == 0 { 0.68 } else { 0.32 };
            g_l += pluck * lr_bias;
            g_r += pluck * (1.0 - lr_bias);
        }
        let gl = gtr_lp.process(0, g_l);
        let gr = gtr_lp.process(1, g_r);
        guitar.samples[f * 2] = gl;
        guitar.samples[f * 2 + 1] = gr;

        // 4. Stereo Atmospheric Pad / Ambience FX
        let mut p_l = 0.0f32;
        let mut p_r = 0.0f32;
        let lfo = 0.5 + 0.5 * (2.0 * PI * 0.22 * t).sin();
        for (n_idx, &semi) in chord.iter().enumerate() {
            let hz = semitone_hz(chord_root * 0.5, semi);
            pad_phases[n_idx] = (pad_phases[n_idx] + 2.0 * PI * hz / srf) % (2.0 * PI);
            let s = pad_phases[n_idx].sin() * 0.14;
            if n_idx % 2 == 0 {
                p_l += s * (0.4 + 0.6 * lfo);
                p_r += s * (0.4 + 0.6 * (1.0 - lfo));
            } else {
                p_l += s * (0.4 + 0.6 * (1.0 - lfo));
                p_r += s * (0.4 + 0.6 * lfo);
            }
        }
        let al = pad_lp.process(0, p_l);
        let ar = pad_lp.process(1, p_r);
        ambience_fx.samples[f * 2] = al;
        ambience_fx.samples[f * 2 + 1] = ar;

        // 5. Balanced instrumental bed
        combined_bed.samples[f * 2] = (b_filt * 0.48 + kl * 0.32 + gl * 0.30 + al * 0.22).tanh() * 0.92;
        combined_bed.samples[f * 2 + 1] = (b_filt * 0.48 + kr * 0.32 + gr * 0.30 + ar * 0.22).tanh() * 0.92;
    }

    GenreInstrumentStems {
        bass,
        guitar,
        keys_synths,
        ambience_fx,
        combined_bed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_synthpop_and_jazz_produce_distinct_isolated_stems() {
        let pop = render_genre_instrument_stems(
            "Global Radio Pop Hit",
            "upbeat synthpop anthem",
            "F# Minor",
            185.0,
            128,
            2.0,
            48_000,
        );
        let jazz = render_genre_instrument_stems(
            "Modal Jazz & Bebop",
            "smooth jazz quartet",
            "Bb Major",
            116.54,
            110,
            2.0,
            48_000,
        );
        assert!(pop.bass.rms_level() > 0.05);
        assert!(pop.keys_synths.rms_level() > 0.03);
        assert!(pop.guitar.rms_level() > 0.01);
        assert!(jazz.bass.rms_level() > 0.05);
        assert!(jazz.keys_synths.rms_level() > 0.02);
        // Verify they are genuinely distinct waveforms (not identical Reggae clones)
        let diff: f32 = pop
            .keys_synths
            .samples
            .iter()
            .zip(&jazz.keys_synths.samples)
            .take(4096)
            .map(|(a, b)| (a - b).abs())
            .sum();
        assert!(diff > 5.0);
    }
}
