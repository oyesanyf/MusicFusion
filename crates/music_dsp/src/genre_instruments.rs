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

/// Anti-aliased PolyBLEP residual for clean virtual-analog sawtooth oscillators (zero harsh digital buzz).
#[inline]
fn poly_blep(t: f32, dt: f32) -> f32 {
    if dt <= 0.0 {
        return 0.0;
    }
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

/// Band-limited virtual-analog sawtooth wave in [-1.0, 1.0] given normalized phase `t` in [0, 1).
#[inline]
fn poly_blep_saw(phase_norm: f32, dt: f32) -> f32 {
    let raw = 2.0 * phase_norm - 1.0;
    raw - poly_blep(phase_norm, dt)
}

/// Warm single-pole dynamic low-pass filter for smooth time-varying Juno/Moog filter sweeps.
#[derive(Debug, Clone, Copy)]
struct SmoothAnalogLp {
    y1_l: f32,
    y2_l: f32,
    y1_r: f32,
    y2_r: f32,
}

impl SmoothAnalogLp {
    const fn new() -> Self {
        Self { y1_l: 0.0, y2_l: 0.0, y1_r: 0.0, y2_r: 0.0 }
    }

    #[inline]
    fn process_stereo(&mut self, in_l: f32, in_r: f32, cutoff_hz: f32, sr: f32) -> (f32, f32) {
        let fc = cutoff_hz.clamp(80.0, sr * 0.42);
        let alpha = (2.0 * PI * fc / sr).clamp(0.002, 0.92);
        self.y1_l += alpha * (in_l - self.y1_l);
        self.y2_l += alpha * (self.y1_l - self.y2_l);
        self.y1_r += alpha * (in_r - self.y1_r);
        self.y2_r += alpha * (self.y1_r - self.y2_r);
        (self.y2_l, self.y2_r)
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
    let mut bass_harm_phase = 0.0f32; // normalized [0, 1) for PolyBLEP saw
    let mut key_phases = [0.0f32; 4];      // normalized [0, 1)
    let mut detune_l_phases = [0.0f32; 4]; // -8 cents stereo voice
    let mut detune_r_phases = [0.0f32; 4]; // +8 cents stereo voice
    let mut gtr_phases = [0.0f32; 4];
    let mut pad_phases = [0.0f32; 4];

    // Dynamic analog filters & vocal-pocket EQ carve (1,250 Hz, -4.2 dB) so lead vocals sit crystal-clear
    let mut bass_analog_lp = SmoothAnalogLp::new();
    let mut keys_analog_lp = SmoothAnalogLp::new();
    let mut keys_vox_notch = SrBiquad::peaking(1250.0, 0.85, -4.2, srf);
    let mut gtr_analog_lp = SmoothAnalogLp::new();
    let mut gtr_vox_notch = SrBiquad::peaking(1350.0, 0.9, -3.5, srf);
    let mut pad_lp = SrBiquad::lowpass(1900.0, 0.707, srf);

    // Dotted-eighth tempo-synced stereo ping-pong delay buffer for dreamy synthpop pluck/arpeggio
    let delay_l_len = ((beat_secs * 0.75 * srf).round() as usize).clamp(128, sr as usize * 2);
    let delay_r_len = ((beat_secs * 0.50 * srf).round() as usize).clamp(128, sr as usize * 2);
    let mut arp_delay_l = vec![0.0f32; delay_l_len];
    let mut arp_delay_r = vec![0.0f32; delay_r_len];
    let mut arp_dl_idx = 0usize;
    let mut arp_dr_idx = 0usize;

    // Musical 16-step synthpop arpeggio pattern (-1 = melodic rest so groove breathes!)
    const SYNTH_ARP_STEPS: [i8; 16] = [0, -1, 2, 1, 3, -1, 2, 1, 0, 2, 3, -1, 2, 1, 3, -1];

    for f in 0..frames {
        let t = f as f32 / srf;
        let song_frac = (t / duration_secs.max(1.0)).clamp(0.0, 1.0);
        let bar_idx = (t / bar_secs).floor() as usize;
        let bar_pos = (t % bar_secs) / bar_secs; // 0.0..1.0 within bar
        let beat_pos = (t % beat_secs) / beat_secs; // 0.0..1.0 within beat
        let eighth_pos = (t % (beat_secs * 0.5)) / (beat_secs * 0.5);
        let sixteenth_pos = (t % (beat_secs * 0.25)) / (beat_secs * 0.25);
        let sixteenth_idx = ((t / (beat_secs * 0.25)).floor() as usize) % 16;

        // Song-wide dynamic arrangement energy curve (Intro -> Verse 1 -> Pre-Chorus -> Chorus -> Verse 2 -> Bridge -> Outro)
        let (sec_brightness, sec_keys_lvl, sec_arp_lvl, sec_bass_lvl) = if duration_secs < 12.0 {
            (0.75f32, 0.85f32, 0.80f32, 0.90f32)
        } else if song_frac < 0.07 {
            // Intro swell
            let u = song_frac / 0.07;
            (0.28 + 0.20 * u, 0.65 + 0.20 * u, 0.35 * u, 0.45 + 0.35 * u)
        } else if song_frac < 0.30 {
            // Intimate Verse 1 (warm filter, uncluttered pocket for vocals)
            (0.38, 0.62, 0.42, 0.82)
        } else if song_frac < 0.38 {
            // Pre-Chorus Lift
            let u = (song_frac - 0.30) / 0.08;
            (0.40 + 0.45 * u, 0.68 + 0.24 * u, 0.50 + 0.38 * u, 0.88 + 0.10 * u)
        } else if song_frac < 0.64 {
            // Full Shimmering Chorus
            (0.95, 1.00, 0.95, 1.00)
        } else if song_frac < 0.77 {
            // Groovy Verse 2
            (0.52, 0.72, 0.58, 0.88)
        } else if song_frac < 0.90 {
            // Intimate Atmospheric Bridge (bass & arp pull back for vocal emotion)
            (0.32, 0.76, 0.22, 0.45)
        } else {
            // Warm Analog Outro Fade
            let u = ((1.0 - song_frac) / 0.10).clamp(0.0, 1.0);
            (0.22 + 0.25 * u, 0.70 * u, 0.28 * u, 0.55 * u)
        };

        let chord = prog[bar_idx % prog.len()];

        // 1. Genre-specific Analog Bassline (Pure 44-88 Hz Sub + Filtered Moog/Juno Punch)
        let bass_semi = match family {
            GenreSynthFamily::JazzSoulRnb => {
                let walk_step = ((bar_pos * 4.0).floor() as usize) % 4;
                chord[walk_step]
            }
            GenreSynthFamily::AfrobeatsAmapiano => {
                if sixteenth_idx == 6 || sixteenth_idx == 12 {
                    chord[0] + 12.0
                } else {
                    chord[0]
                }
            }
            GenreSynthFamily::PopSynthElectronic => {
                // Driving synthpop octave bounce on off-8th notes during Chorus
                if sec_brightness > 0.75 && matches!(sixteenth_idx, 6 | 14) {
                    chord[0] + 12.0
                } else {
                    chord[0]
                }
            }
            _ => chord[0],
        };
        let mut bass_hz = semitone_hz(bass_root, bass_semi);
        if family == GenreSynthFamily::HipHopTrap && bar_pos > 0.75 {
            bass_hz *= 1.0 + (bar_pos - 0.75) * 0.45;
        }
        bass_phase = (bass_phase + 2.0 * PI * bass_hz / srf) % (2.0 * PI);
        let b_dt = (bass_hz * 2.0 / srf).clamp(1e-5, 0.45);
        bass_harm_phase = (bass_harm_phase + b_dt) % 1.0;

        let bass_env = match family {
            GenreSynthFamily::PopSynthElectronic => {
                // Smooth four-on-the-floor sidechain pump + tight 8th-note Juno bass pluck
                let duck = (beat_pos * 4.8).clamp(0.28, 1.0);
                let pulse = 0.58 + 0.42 * (-eighth_pos * 2.4).exp();
                pulse * duck
            }
            GenreSynthFamily::HipHopTrap => {
                let hit_env = if bar_pos < 0.5 {
                    (-bar_pos * 3.8).exp()
                } else {
                    (-((bar_pos - 0.5) * 4.5)).exp()
                };
                hit_env.clamp(0.08, 1.0)
            }
            GenreSynthFamily::AfrobeatsAmapiano => {
                let hit = matches!(sixteenth_idx, 0 | 3 | 6 | 10 | 12);
                if hit { (-sixteenth_pos * 4.2).exp() } else { 0.12 }
            }
            GenreSynthFamily::RockBluesMetal => 0.42 + 0.58 * (-eighth_pos * 3.0).exp(),
            _ => (-beat_pos * 2.4).exp().max(0.22),
        };

        let bass_sub = bass_phase.sin() * 0.74;
        let bass_upper = match family {
            GenreSynthFamily::RockBluesMetal => {
                ((2.0 * PI * bass_harm_phase).sin() * 0.42 + poly_blep_saw(bass_harm_phase, b_dt) * 0.30).tanh()
            }
            GenreSynthFamily::PopSynthElectronic => {
                poly_blep_saw(bass_harm_phase, b_dt) * 0.34 + (2.0 * PI * bass_harm_phase).sin() * 0.24
            }
            _ => (2.0 * PI * bass_harm_phase).sin() * 0.26,
        };
        // Fast analog filter pluck on the upper bass harmonics while keeping pure sub clean
        let bass_cutoff = match family {
            GenreSynthFamily::PopSynthElectronic => 180.0 + 780.0 * (-eighth_pos * 5.2).exp() * (0.45 + 0.55 * sec_brightness),
            GenreSynthFamily::RockBluesMetal => 560.0,
            _ => 240.0,
        };
        let (b_up_l, _) = bass_analog_lp.process_stereo(bass_upper, bass_upper, bass_cutoff, srf);
        let b_out = ((bass_sub + b_up_l) * bass_env * sec_bass_lvl * 0.82).tanh();
        bass.samples[f * 2] = b_out;
        bass.samples[f * 2 + 1] = b_out;

        // 2. Lush Juno-106 / Prophet-5 Stereo Supersaw & Warm Studio Keys (`keys_synths`)
        let mut keys_l = 0.0f32;
        let mut keys_r = 0.0f32;
        // Subtle 0.42 Hz analog BBD chorus pitch drift
        let chorus_lfo = (2.0 * PI * 0.42 * t).sin() * 0.0022;
        let key_env = match family {
            GenreSynthFamily::PopSynthElectronic => {
                // Smooth lush chord pad swell + subtle sidechain breathe on kick
                let attack = (bar_pos * 18.0).min(1.0);
                let sidechain = (beat_pos * 4.2).clamp(0.42, 1.0);
                attack * sidechain * sec_keys_lvl
            }
            GenreSynthFamily::JazzSoulRnb => {
                let e = if bar_pos < 0.62 { (-bar_pos * 2.2).exp() } else { (-((bar_pos - 0.62) * 3.5)).exp() };
                e * sec_keys_lvl
            }
            GenreSynthFamily::AfrobeatsAmapiano => {
                let e = if matches!(sixteenth_idx, 0 | 3 | 6 | 8 | 11 | 14) { (-sixteenth_pos * 4.5).exp() } else { 0.12 };
                e * sec_keys_lvl
            }
            GenreSynthFamily::GospelCinematic => (0.45 + 0.55 * (bar_pos * PI).sin()).clamp(0.2, 1.0) * sec_keys_lvl,
            _ => (-beat_pos * 2.2).exp().max(0.22) * sec_keys_lvl,
        };

        for (n_idx, &semi) in chord.iter().enumerate() {
            let hz = semitone_hz(chord_root, semi);
            let dt_c = (hz / srf).clamp(1e-5, 0.45);
            let dt_l = (hz * (0.9954 + chorus_lfo) / srf).clamp(1e-5, 0.45);
            let dt_r = (hz * (1.0046 - chorus_lfo) / srf).clamp(1e-5, 0.45);
            key_phases[n_idx] = (key_phases[n_idx] + dt_c) % 1.0;
            detune_l_phases[n_idx] = (detune_l_phases[n_idx] + dt_l) % 1.0;
            detune_r_phases[n_idx] = (detune_r_phases[n_idx] + dt_r) % 1.0;

            let pc = key_phases[n_idx];
            let pl = detune_l_phases[n_idx];
            let pr = detune_r_phases[n_idx];

            let (vl, vr) = match family {
                GenreSynthFamily::PopSynthElectronic => {
                    // Warm band-limited 3-voice stereo Juno supersaw + warm fundamental triangle/sine body
                    let sc = poly_blep_saw(pc, dt_c) * 0.22 + (2.0 * PI * pc).sin() * 0.26;
                    let sl = poly_blep_saw(pl, dt_l) * 0.26;
                    let sr_v = poly_blep_saw(pr, dt_r) * 0.26;
                    (sc + sl * 0.85 + sr_v * 0.25, sc + sr_v * 0.85 + sl * 0.25)
                }
                GenreSynthFamily::JazzSoulRnb => {
                    let w = 2.0 * PI * pc;
                    let rhodes = w.sin() * 0.65 + (w * 2.0).sin() * 0.18 + (w * 3.0).sin() * 0.08 * (-beat_pos * 6.0).exp();
                    let p_w = if n_idx % 2 == 0 { 0.62 } else { 0.38 };
                    (rhodes * p_w, rhodes * (1.0 - p_w))
                }
                GenreSynthFamily::GospelCinematic => {
                    let w = 2.0 * PI * pc;
                    let wl = 2.0 * PI * pl;
                    let wr = 2.0 * PI * pr;
                    (w.sin() * 0.48 + wl.sin() * 0.32 + (w * 2.0).sin() * 0.12,
                     w.sin() * 0.48 + wr.sin() * 0.32 + (w * 2.0).sin() * 0.12)
                }
                _ => {
                    let w = 2.0 * PI * pc;
                    let v = w.sin() * 0.60 + (w * 2.0).sin() * 0.20 + (2.0 * PI * pl).sin() * 0.18;
                    let p_w = if n_idx % 2 == 0 { 0.62 } else { 0.38 };
                    (v * p_w, v * (1.0 - p_w))
                }
            };
            keys_l += vl * 0.24;
            keys_r += vr * 0.24;
        }
        let keys_cutoff = match family {
            GenreSynthFamily::PopSynthElectronic => 680.0 + sec_brightness * 2900.0 + 380.0 * (bar_pos * PI).sin(),
            GenreSynthFamily::JazzSoulRnb => 2200.0,
            GenreSynthFamily::GospelCinematic => 3200.0,
            _ => 2600.0,
        };
        let (k_lp_l, k_lp_r) = keys_analog_lp.process_stereo(keys_l * key_env, keys_r * key_env, keys_cutoff, srf);
        let kl = keys_vox_notch.process(0, k_lp_l).clamp(-0.92, 0.92);
        let kr = keys_vox_notch.process(1, k_lp_r).clamp(-0.92, 0.92);
        keys_synths.samples[f * 2] = kl;
        keys_synths.samples[f * 2 + 1] = kr;

        // 3. Dreamy Synthpop Pluck / Bell Arpeggio with Stereo Ping-Pong Delay (`guitar` stem)
        let mut g_l = 0.0f32;
        let mut g_r = 0.0f32;
        let arp_step = SYNTH_ARP_STEPS[sixteenth_idx];
        let active_arp_idx = if arp_step >= 0 { (arp_step as usize) % chord.len() } else { usize::MAX };
        for (n_idx, &semi) in chord.iter().enumerate() {
            let octave_mul = if family == GenreSynthFamily::PopSynthElectronic { 2.0 } else { 1.0 };
            let hz = semitone_hz(chord_root * octave_mul, semi);
            let g_dt = (hz / srf).clamp(1e-5, 0.45);
            gtr_phases[n_idx] = (gtr_phases[n_idx] + g_dt) % 1.0;
            let p = gtr_phases[n_idx];
            let w = 2.0 * PI * p;
            let pluck = match family {
                GenreSynthFamily::PopSynthElectronic => {
                    // Warm glassy synthpop FM-bell + filtered analog pluck (zero harsh buzzer!)
                    if n_idx == active_arp_idx {
                        let attack = (sixteenth_pos * 18.0).min(1.0);
                        let decay = (-sixteenth_pos * 5.4).exp();
                        let fm_bell = (w + (w * 2.0).sin() * 0.55 * (-sixteenth_pos * 9.0).exp()).sin();
                        let warm_saw = poly_blep_saw(p, g_dt) * 0.25;
                        (fm_bell * 0.72 + warm_saw) * attack * decay * 0.34 * sec_arp_lvl
                    } else {
                        0.0
                    }
                }
                GenreSynthFamily::RockBluesMetal => {
                    let drive = ((w.sin() + (w * 2.0).sin() * 0.5 + poly_blep_saw(p, g_dt) * 0.35) * 2.0).tanh();
                    let strum_env = 0.35 + 0.65 * (-eighth_pos * 3.5).exp();
                    drive * strum_env * 0.26 * sec_arp_lvl
                }
                GenreSynthFamily::FolkAcousticCountry => {
                    let strum = (-eighth_pos * 4.8).exp();
                    (w.sin() * 0.62 + (w * 2.0).sin() * 0.24 + (w * 3.0).sin() * 0.10) * strum * 0.28 * sec_arp_lvl
                }
                GenreSynthFamily::AfrobeatsAmapiano => {
                    if n_idx == (sixteenth_idx % chord.len()) && matches!(sixteenth_idx, 0 | 2 | 5 | 8 | 11 | 14) {
                        (w.sin() * 0.72 + (w * 2.0).sin() * 0.28) * (-sixteenth_pos * 7.5).exp() * 0.36 * sec_arp_lvl
                    } else {
                        0.0
                    }
                }
                _ => {
                    if n_idx == (sixteenth_idx % chord.len()) {
                        (w.sin() * 0.75 + (w * 2.0).sin() * 0.25) * (-eighth_pos * 5.0).exp() * 0.24 * sec_arp_lvl
                    } else {
                        0.0
                    }
                }
            };
            let lr_bias = if n_idx % 2 == 0 { 0.68 } else { 0.32 };
            g_l += pluck * lr_bias;
            g_r += pluck * (1.0 - lr_bias);
        }

        // Tempo-synced dotted-eighth ping-pong echo on synthpop arpeggios for lush stereo space
        let (gl_raw, gr_raw) = if family == GenreSynthFamily::PopSynthElectronic {
            let tap_l = arp_delay_l[arp_dl_idx];
            let tap_r = arp_delay_r[arp_dr_idx];
            arp_delay_l[arp_dl_idx] = (g_l + tap_r * 0.38).clamp(-0.95, 0.95);
            arp_delay_r[arp_dr_idx] = (g_r + tap_l * 0.38).clamp(-0.95, 0.95);
            arp_dl_idx = (arp_dl_idx + 1) % delay_l_len;
            arp_dr_idx = (arp_dr_idx + 1) % delay_r_len;
            (g_l + tap_l * 0.42, g_r + tap_r * 0.42)
        } else {
            (g_l, g_r)
        };

        let gtr_cutoff = if family == GenreSynthFamily::PopSynthElectronic {
            900.0 + sec_brightness * 2800.0
        } else {
            3600.0
        };
        let (g_lp_l, g_lp_r) = gtr_analog_lp.process_stereo(gl_raw, gr_raw, gtr_cutoff, srf);
        let gl = gtr_vox_notch.process(0, g_lp_l).clamp(-0.92, 0.92);
        let gr = gtr_vox_notch.process(1, g_lp_r).clamp(-0.92, 0.92);
        guitar.samples[f * 2] = gl;
        guitar.samples[f * 2 + 1] = gr;

        // 4. Wide Atmospheric Shimmer Pad (`ambience_fx`)
        let mut p_l = 0.0f32;
        let mut p_r = 0.0f32;
        let lfo = 0.5 + 0.5 * (2.0 * PI * 0.18 * t).sin();
        let pad_gain = 0.12 + 0.08 * sec_brightness;
        for (n_idx, &semi) in chord.iter().enumerate() {
            let hz = semitone_hz(chord_root * 0.5, semi);
            pad_phases[n_idx] = (pad_phases[n_idx] + 2.0 * PI * hz / srf) % (2.0 * PI);
            let s = (pad_phases[n_idx].sin() * 0.72 + (pad_phases[n_idx] * 2.0).sin() * 0.28) * pad_gain;
            if n_idx % 2 == 0 {
                p_l += s * (0.35 + 0.65 * lfo);
                p_r += s * (0.35 + 0.65 * (1.0 - lfo));
            } else {
                p_l += s * (0.35 + 0.65 * (1.0 - lfo));
                p_r += s * (0.35 + 0.65 * lfo);
            }
        }
        let al = pad_lp.process(0, p_l);
        let ar = pad_lp.process(1, p_r);
        ambience_fx.samples[f * 2] = al;
        ambience_fx.samples[f * 2 + 1] = ar;

        // 5. Balanced instrumental bed
        combined_bed.samples[f * 2] = (b_out * 0.48 + kl * 0.34 + gl * 0.28 + al * 0.22).tanh() * 0.92;
        combined_bed.samples[f * 2 + 1] = (b_out * 0.48 + kr * 0.34 + gr * 0.28 + ar * 0.22).tanh() * 0.92;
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
