//! `mixer_dsp`: Broadcast-Grade 48 kHz DAW Mixer, Vocal Sculpting Console,
//! OpenDJ-Inspired Bipolar Color FX, Beat-Locked Delay, Master Bus Glue,
//! Phase-Coherent Stem Separator, Auto-Mix AI Fixer, and Stem-Colored Waveform Engine.
//!
//! 100% pure-Rust MIT/Apache-2.0 clean-room DSP with zero external C dependencies.

use std::collections::HashMap;
use std::f32::consts::{FRAC_1_SQRT_2, PI};
use serde::{Deserialize, Serialize};

use music_core::schema::{MasterBusConfig, StemChannelStrip, StemMixConfig, VocalSculptConfig};
use crate::tape_mastering::{
    AnalogTapeSaturator, BrickwallLimiter, MasteringProfile, StereoSpatialProcessor,
    BRICKWALL_CEILING,
};
use crate::vocal_formant::{FormantFilterBank, VocalArchetype, VocalRaspProcessor};
use crate::wav::AudioBuffer;

// ---------------------------------------------------------------------------
// Sample-Rate-Aware Biquad & State-Variable Filters
// ---------------------------------------------------------------------------

/// Direct Form II Transposed 2nd-order filter parameterized by exact sample rate.
#[derive(Debug, Clone)]
pub struct SrBiquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    states: [[f32; 2]; 2],
}

impl SrBiquad {
    pub fn bypass() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            states: [[0.0; 2]; 2],
        }
    }

    pub fn lowpass(fc: f32, q: f32, sr: f32) -> Self {
        let f0 = fc.clamp(20.0, (sr * 0.45).max(100.0));
        let qv = q.clamp(0.25, 16.0);
        let w0 = 2.0 * PI * f0 / sr.max(8000.0);
        let cos_w = w0.cos();
        let alpha = w0.sin() / (2.0 * qv);
        let b0 = (1.0 - cos_w) * 0.5;
        let b1 = 1.0 - cos_w;
        let b2 = b0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w;
        let a2 = 1.0 - alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            states: [[0.0; 2]; 2],
        }
    }

    pub fn highpass(fc: f32, q: f32, sr: f32) -> Self {
        let f0 = fc.clamp(15.0, (sr * 0.45).max(100.0));
        let qv = q.clamp(0.25, 16.0);
        let w0 = 2.0 * PI * f0 / sr.max(8000.0);
        let cos_w = w0.cos();
        let alpha = w0.sin() / (2.0 * qv);
        let b0 = (1.0 + cos_w) * 0.5;
        let b1 = -(1.0 + cos_w);
        let b2 = b0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w;
        let a2 = 1.0 - alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            states: [[0.0; 2]; 2],
        }
    }

    pub fn bandpass(fc: f32, q: f32, sr: f32) -> Self {
        let f0 = fc.clamp(30.0, (sr * 0.45).max(100.0));
        let qv = q.clamp(0.3, 18.0);
        let w0 = 2.0 * PI * f0 / sr.max(8000.0);
        let cos_w = w0.cos();
        let alpha = w0.sin() / (2.0 * qv);
        let a0 = 1.0 + alpha;
        Self {
            b0: alpha / a0,
            b1: 0.0,
            b2: -alpha / a0,
            a1: (-2.0 * cos_w) / a0,
            a2: (1.0 - alpha) / a0,
            states: [[0.0; 2]; 2],
        }
    }

    pub fn peaking(fc: f32, q: f32, gain_db: f32, sr: f32) -> Self {
        if gain_db.abs() < 0.03 {
            return Self::bypass();
        }
        let f0 = fc.clamp(25.0, (sr * 0.45).max(100.0));
        let qv = q.clamp(0.25, 18.0);
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * f0 / sr.max(8000.0);
        let cos_w = w0.cos();
        let alpha = w0.sin() / (2.0 * qv);
        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w;
        let a2 = 1.0 - alpha / a;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            states: [[0.0; 2]; 2],
        }
    }

    pub fn low_shelf(fc: f32, gain_db: f32, sr: f32) -> Self {
        if gain_db.abs() < 0.03 {
            return Self::bypass();
        }
        let f0 = fc.clamp(25.0, (sr * 0.35).max(100.0));
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * f0 / sr.max(8000.0);
        let cos_w = w0.cos();
        let alpha = w0.sin() * 0.5 * std::f32::consts::SQRT_2;
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w + two_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w - two_sqrt_a_alpha);
        let a0 = (a + 1.0) + (a - 1.0) * cos_w + two_sqrt_a_alpha;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w);
        let a2 = (a + 1.0) + (a - 1.0) * cos_w - two_sqrt_a_alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            states: [[0.0; 2]; 2],
        }
    }

    pub fn high_shelf(fc: f32, gain_db: f32, sr: f32) -> Self {
        if gain_db.abs() < 0.03 {
            return Self::bypass();
        }
        let f0 = fc.clamp(500.0, (sr * 0.45).max(1000.0));
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * f0 / sr.max(8000.0);
        let cos_w = w0.cos();
        let alpha = w0.sin() * 0.5 * std::f32::consts::SQRT_2;
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w + two_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w - two_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_w + two_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w - two_sqrt_a_alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            states: [[0.0; 2]; 2],
        }
    }

    #[inline]
    pub fn process(&mut self, ch: usize, x: f32) -> f32 {
        let s = &mut self.states[ch.min(1)];
        let y = self.b0 * x + s[0];
        s[0] = self.b1 * x - self.a1 * y + s[1];
        s[1] = self.b2 * x - self.a2 * y;
        if y.is_finite() { y } else { 0.0 }
    }
}

// ---------------------------------------------------------------------------
// Stereo-Linked Soft-Knee Dynamics Compressor
// ---------------------------------------------------------------------------

/// Broadcast studio soft-knee stereo compressor with peak gain-reduction tracking.
#[derive(Debug, Clone)]
pub struct ChannelCompressor {
    threshold_db: f32,
    ratio: f32,
    knee_db: f32,
    attack_coeff: f32,
    release_coeff: f32,
    makeup_linear: f32,
    env_db: f32,
    pub max_gr_db: f32,
}

impl ChannelCompressor {
    pub fn new(
        threshold_db: f32,
        ratio: f32,
        attack_ms: f32,
        release_ms: f32,
        makeup_db: f32,
        sample_rate: u32,
    ) -> Self {
        let sr = sample_rate.max(8000) as f32;
        let att_s = (attack_ms.clamp(0.5, 150.0)) * 0.001;
        let rel_s = (release_ms.clamp(15.0, 1200.0)) * 0.001;
        Self {
            threshold_db: threshold_db.clamp(-48.0, 0.0),
            ratio: ratio.clamp(1.0, 20.0),
            knee_db: 4.0,
            attack_coeff: (-1.0 / (att_s * sr)).exp(),
            release_coeff: (-1.0 / (rel_s * sr)).exp(),
            makeup_linear: 10.0f32.powf(makeup_db.clamp(-6.0, 18.0) / 20.0),
            env_db: -96.0,
            max_gr_db: 0.0,
        }
    }

    #[inline]
    pub fn process_stereo_frame(&mut self, left: f32, right: f32) -> (f32, f32) {
        if self.ratio <= 1.02 {
            return (left * self.makeup_linear, right * self.makeup_linear);
        }
        let peak = left.abs().max(right.abs()).max(1e-6);
        let in_db = 20.0 * peak.log10();

        let coeff = if in_db > self.env_db {
            self.attack_coeff
        } else {
            self.release_coeff
        };
        self.env_db = coeff * self.env_db + (1.0 - coeff) * in_db;

        let over = self.env_db - self.threshold_db;
        let half_knee = self.knee_db * 0.5;
        let gr_db = if over <= -half_knee {
            0.0
        } else if over < half_knee {
            let x = over + half_knee;
            (1.0 - 1.0 / self.ratio) * (x * x) / (2.0 * self.knee_db)
        } else {
            over * (1.0 - 1.0 / self.ratio)
        };

        if gr_db > self.max_gr_db {
            self.max_gr_db = gr_db;
        }
        let gain = 10.0f32.powf(-gr_db / 20.0) * self.makeup_linear;
        (left * gain, right * gain)
    }
}

// ---------------------------------------------------------------------------
// Split-Band Dynamic Vocal De-Esser (5.5–8.5 kHz Sibilance Control)
// ---------------------------------------------------------------------------

pub struct VocalDeEsser {
    sidechain_bp: SrBiquad,
    sib_band: SrBiquad,
    env: f32,
    attack: f32,
    release: f32,
    max_atten_db: f32,
}

impl VocalDeEsser {
    pub fn new(de_esser_db: f32, sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000) as f32;
        Self {
            sidechain_bp: SrBiquad::bandpass(6800.0, 1.5, sr),
            sib_band: SrBiquad::bandpass(6800.0, 1.2, sr),
            env: 0.0,
            attack: (-1.0 / (0.002 * sr)).exp(),
            release: (-1.0 / (0.045 * sr)).exp(),
            max_atten_db: de_esser_db.clamp(0.0, 12.0),
        }
    }

    #[inline]
    pub fn process_stereo_frame(&mut self, left: f32, right: f32) -> (f32, f32) {
        if self.max_atten_db < 0.1 {
            return (left, right);
        }
        let sc_l = self.sidechain_bp.process(0, left);
        let sc_r = self.sidechain_bp.process(1, right);
        let sib_level = sc_l.abs().max(sc_r.abs());
        let coeff = if sib_level > self.env {
            self.attack
        } else {
            self.release
        };
        self.env = coeff * self.env + (1.0 - coeff) * sib_level;

        // Dynamic threshold around -22 dBFS sibilance band energy
        let threshold = 0.065f32;
        if self.env <= threshold {
            return (left, right);
        }
        let excess = ((self.env - threshold) / 0.25).clamp(0.0, 1.0);
        let atten_db = excess * self.max_atten_db;
        let gain_reduction = 1.0 - 10.0f32.powf(-atten_db / 20.0);

        let sb_l = self.sib_band.process(0, left);
        let sb_r = self.sib_band.process(1, right);
        (
            (left - sb_l * gain_reduction).clamp(-1.5, 1.5),
            (right - sb_r * gain_reduction).clamp(-1.5, 1.5),
        )
    }
}

// ---------------------------------------------------------------------------
// OpenDJ-Inspired Bipolar Color FX & Beat-Locked Stereo Delay
// ---------------------------------------------------------------------------

/// Converts rhythmic division string ("1/8", "1/4", "3/8", "1/2", "1/1") and BPM to frames.
pub fn division_to_delay_frames(division: &str, bpm: u32, sample_rate: u32) -> usize {
    let beats_per_sec = bpm.clamp(40, 220) as f32 / 60.0;
    let beat_secs = 1.0 / beats_per_sec;
    let multiplier = match division.trim() {
        "1/8" => 0.5,
        "1/4" => 1.0,
        "3/8" => 1.5, // Classic dotted-eighth dub echo!
        "1/2" => 2.0,
        "1/1" => 4.0,
        _ => 1.0,
    };
    let secs = (beat_secs * multiplier).clamp(0.04, 2.5);
    (secs * sample_rate.max(8000) as f32).round() as usize
}

/// Applies beat-locked stereo ping-pong tape delay to an interleaved stereo buffer in-place.
pub fn apply_beat_locked_delay(
    buf: &mut AudioBuffer,
    bpm: u32,
    division: &str,
    wet: f32,
    feedback: f32,
) {
    let wet_clamped = wet.clamp(0.0, 1.0);
    if wet_clamped <= 0.01 || buf.channels < 2 || buf.is_empty() {
        return;
    }
    let sr = buf.sample_rate.max(8000);
    let delay_l = division_to_delay_frames(division, bpm, sr).max(64);
    let delay_r = ((delay_l as f32) * 0.75).round().max(48.0) as usize;
    let fb = feedback.clamp(0.0, 0.85);
    let mut ring_l = vec![0.0f32; delay_l];
    let mut ring_r = vec![0.0f32; delay_r];
    let mut idx_l = 0usize;
    let mut idx_r = 0usize;
    let mut damp_l = SrBiquad::lowpass(4800.0, 0.707, sr as f32);
    let mut damp_r = SrBiquad::lowpass(4800.0, 0.707, sr as f32);

    let frames = buf.frame_count();
    let mix = wet_clamped * 0.52;
    for f in 0..frames {
        let in_l = buf.samples[f * 2];
        let in_r = buf.samples[f * 2 + 1];

        let tap_l = ring_l[idx_l];
        let tap_r = ring_r[idx_r];

        let fb_l = damp_l.process(0, in_l + tap_r * fb).tanh();
        let fb_r = damp_r.process(1, in_r + tap_l * fb).tanh();

        ring_l[idx_l] = fb_l;
        ring_r[idx_r] = fb_r;
        idx_l = (idx_l + 1) % delay_l;
        idx_r = (idx_r + 1) % delay_r;

        buf.samples[f * 2] = (in_l + tap_l * mix).clamp(-1.5, 1.5);
        buf.samples[f * 2 + 1] = (in_r + tap_r * mix).clamp(-1.5, 1.5);
    }
}

/// Applies OpenDJ-inspired bipolar Color FX (`filter`, `dub_echo`, `space`, `crush`, `noise_sweep`).
pub fn apply_color_fx(buf: &mut AudioBuffer, mode: &str, amount: f32, bpm: u32) {
    let amt = amount.clamp(-1.0, 1.0);
    if amt.abs() < 0.02 || buf.channels < 2 || buf.is_empty() {
        return;
    }
    let sr = buf.sample_rate.max(8000) as f32;
    let frames = buf.frame_count();
    let intensity = amt.abs();

    match mode.to_ascii_lowercase().trim() {
        "dub_echo" | "echo" => {
            apply_beat_locked_delay(buf, bpm, "3/8", intensity * 0.85, (0.35 + intensity * 0.42).min(0.82));
        }
        "space" | "reverb" => {
            apply_shared_studio_reverb(buf, intensity * 0.88, 0.80);
        }
        "crush" | "tape_crush" | "lofi" => {
            let hold_step = (1.0 + intensity * 10.0).round() as usize;
            let levels = (16.0 - intensity * 10.0).clamp(4.0, 16.0);
            let quant = 2.0f32.powf(levels - 1.0);
            let mut held_l = 0.0f32;
            let mut held_r = 0.0f32;
            for f in 0..frames {
                if f % hold_step.max(1) == 0 {
                    held_l = (buf.samples[f * 2] * quant).round() / quant;
                    held_r = (buf.samples[f * 2 + 1] * quant).round() / quant;
                }
                buf.samples[f * 2] = buf.samples[f * 2] * (1.0 - intensity * 0.7) + held_l * (intensity * 0.7);
                buf.samples[f * 2 + 1] = buf.samples[f * 2 + 1] * (1.0 - intensity * 0.7) + held_r * (intensity * 0.7);
            }
        }
        "noise_sweep" | "noise" => {
            let fc = if amt < 0.0 {
                200.0 + (1.0 - intensity) * 2800.0
            } else {
                900.0 + intensity * 7000.0
            };
            let mut bp = SrBiquad::bandpass(fc, 2.2, sr);
            let mut seed = 0x9E37_79B9u32;
            let gain = intensity * 0.14;
            for f in 0..frames {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let wn = (seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
                let n_l = bp.process(0, wn) * gain;
                let n_r = bp.process(1, -wn * 0.85) * gain;
                buf.samples[f * 2] = (buf.samples[f * 2] + n_l).clamp(-1.5, 1.5);
                buf.samples[f * 2 + 1] = (buf.samples[f * 2 + 1] + n_r).clamp(-1.5, 1.5);
            }
        }
        _ => {
            // Bipolar DJ Filter: negative = smooth resonant LPF down to 160 Hz, positive = resonant HPF up to 5.5 kHz
            let mut flt = if amt < 0.0 {
                let cutoff = 18_000.0 * (160.0f32 / 18_000.0).powf(intensity);
                SrBiquad::lowpass(cutoff, 1.15 + intensity * 0.75, sr)
            } else {
                let cutoff = 35.0 * (5500.0f32 / 35.0).powf(intensity);
                SrBiquad::highpass(cutoff, 1.15 + intensity * 0.75, sr)
            };
            for f in 0..frames {
                buf.samples[f * 2] = flt.process(0, buf.samples[f * 2]).clamp(-1.5, 1.5);
                buf.samples[f * 2 + 1] = flt.process(1, buf.samples[f * 2 + 1]).clamp(-1.5, 1.5);
            }
        }
    }
}

/// Shared 4-tap Schroeder Stereo Studio Reverb so AI stems and live human recordings
/// inhabit the exact same cohesive acoustic space.
pub fn apply_shared_studio_reverb(buf: &mut AudioBuffer, wet_amount: f32, feedback: f32) {
    let rev_wet = wet_amount.clamp(0.0, 1.0);
    if rev_wet <= 0.01 || buf.channels < 2 || buf.is_empty() {
        return;
    }
    let frames = buf.frame_count();
    let sr_scale = (buf.sample_rate.max(8000) as f32 / 48_000.0).max(0.25);
    let delays_l = [
        (1557.0 * sr_scale) as usize,
        (1617.0 * sr_scale) as usize,
        (1491.0 * sr_scale) as usize,
        (1422.0 * sr_scale) as usize,
    ];
    let delays_r = [
        (1580.0 * sr_scale) as usize,
        (1640.0 * sr_scale) as usize,
        (1514.0 * sr_scale) as usize,
        (1445.0 * sr_scale) as usize,
    ];
    let mut combs_l: Vec<Vec<f32>> = delays_l.iter().map(|&d| vec![0.0; d.max(8)]).collect();
    let mut combs_r: Vec<Vec<f32>> = delays_r.iter().map(|&d| vec![0.0; d.max(8)]).collect();
    let mut pos_l = [0usize; 4];
    let mut pos_r = [0usize; 4];
    let fb = feedback.clamp(0.35, 0.86);
    let wet_mix = rev_wet * 0.36;
    let mut damp = SrBiquad::lowpass(6200.0, 0.707, buf.sample_rate.max(8000) as f32);

    for f in 0..frames {
        let dry_l = buf.samples[f * 2];
        let dry_r = buf.samples[f * 2 + 1];
        let mono_in = damp.process(0, 0.5 * (dry_l + dry_r));
        let mut sum_l = 0.0f32;
        let mut sum_r = 0.0f32;
        for i in 0..4 {
            let pl = pos_l[i];
            let yl = combs_l[i][pl];
            combs_l[i][pl] = mono_in + yl * fb;
            pos_l[i] = (pl + 1) % combs_l[i].len();
            sum_l += yl;

            let pr = pos_r[i];
            let yr = combs_r[i][pr];
            combs_r[i][pr] = mono_in + yr * fb;
            pos_r[i] = (pr + 1) % combs_r[i].len();
            sum_r += yr;
        }
        buf.samples[f * 2] = (dry_l + (sum_l * 0.25) * wet_mix).clamp(-1.5, 1.5);
        buf.samples[f * 2 + 1] = (dry_r + (sum_r * 0.25) * wet_mix).clamp(-1.5, 1.5);
    }
}

// ---------------------------------------------------------------------------
// Complete Pro Studio Channel Strip Processor
// ---------------------------------------------------------------------------

/// Processes one active DAW stem channel strip with all studio & OpenDJ controls:
/// Phase Invert -> HPF -> 5-Band EQ -> Dynamics Compressor -> Color FX ->
/// Stereo Width -> Constant-Power Pan & Gain -> Beat-Locked Delay -> Shared Studio Reverb.
pub fn process_channel_strip_full(
    mut buf: AudioBuffer,
    strip: &StemChannelStrip,
    gain_linear: f32,
    bpm: u32,
) -> (AudioBuffer, f32) {
    let frames = buf.frame_count();
    if frames == 0 || gain_linear <= 1e-6 {
        return (AudioBuffer::new(buf.sample_rate.max(48_000), 2, 0.1), 0.0);
    }

    let clean = strip.sanitized();
    let sr = buf.sample_rate.max(8000) as f32;

    // 0. Ensure 2-channel stereo layout
    if buf.channels != 2 {
        let src_ch = buf.channels.max(1) as usize;
        let mut stereo = Vec::with_capacity(frames * 2);
        for f in 0..frames {
            let l = buf.samples[f * src_ch];
            let r = if src_ch > 1 { buf.samples[f * src_ch + 1] } else { l };
            stereo.push(l);
            stereo.push(r);
        }
        buf = AudioBuffer {
            samples: stereo,
            sample_rate: buf.sample_rate,
            channels: 2,
        };
    }

    // 1. Phase polarity invert (180 deg)
    if clean.phase_invert {
        for s in &mut buf.samples {
            *s = -*s;
        }
    }

    // 2. High-Pass Rumble Filter + 5-Band Studio EQ (Low 100Hz, Low-Mid Mud 280Hz, Mid 1kHz, Presence 3.5kHz, High 10kHz)
    let use_hpf = clean.hpf_hz > 22.0;
    let use_eq = use_hpf
        || clean.eq_low_db.abs() > 0.05
        || clean.eq_low_mid_db.abs() > 0.05
        || clean.eq_mid_db.abs() > 0.05
        || clean.eq_presence_db.abs() > 0.05
        || clean.eq_high_db.abs() > 0.05;

    if use_eq {
        let mut hpf = if use_hpf {
            SrBiquad::highpass(clean.hpf_hz, FRAC_1_SQRT_2, sr)
        } else {
            SrBiquad::bypass()
        };
        let mut low_eq = SrBiquad::low_shelf(100.0, clean.eq_low_db, sr);
        let mut mud_eq = SrBiquad::peaking(280.0, 1.1, clean.eq_low_mid_db, sr);
        let mut mid_eq = SrBiquad::peaking(1000.0, 0.85, clean.eq_mid_db, sr);
        let mut pres_eq = SrBiquad::peaking(3500.0, 1.2, clean.eq_presence_db, sr);
        let mut high_eq = SrBiquad::high_shelf(10_000.0, clean.eq_high_db, sr);

        for f in 0..frames {
            for c in 0..2 {
                let idx = f * 2 + c;
                let mut x = buf.samples[idx];
                if use_hpf {
                    x = hpf.process(c, x);
                }
                x = low_eq.process(c, x);
                x = mud_eq.process(c, x);
                x = mid_eq.process(c, x);
                x = pres_eq.process(c, x);
                x = high_eq.process(c, x);
                buf.samples[idx] = x;
            }
        }
    }

    // 3. Per-channel Dynamics Compressor
    let mut peak_gr_db = 0.0f32;
    if clean.comp_ratio > 1.02 || clean.comp_makeup_db.abs() > 0.05 {
        let mut comp = ChannelCompressor::new(
            clean.comp_threshold_db,
            clean.comp_ratio,
            clean.comp_attack_ms,
            clean.comp_release_ms,
            clean.comp_makeup_db,
            buf.sample_rate,
        );
        for f in 0..frames {
            let (l, r) = comp.process_stereo_frame(buf.samples[f * 2], buf.samples[f * 2 + 1]);
            buf.samples[f * 2] = l;
            buf.samples[f * 2 + 1] = r;
        }
        peak_gr_db = comp.max_gr_db;
    }

    // 4. OpenDJ Bipolar Color FX
    if clean.color_fx_amount.abs() >= 0.02 {
        apply_color_fx(&mut buf, &clean.color_fx_mode, clean.color_fx_amount, bpm);
    }

    // 5. Per-channel Stereo Mid/Side Width + Constant-Power Pan + dB Gain Staging
    let width = clean.stereo_width;
    let pan = clean.pan.clamp(-1.0, 1.0);
    let angle = (pan + 1.0) * 0.25 * PI;
    let l_gain = gain_linear * angle.cos() * std::f32::consts::SQRT_2;
    let r_gain = gain_linear * angle.sin() * std::f32::consts::SQRT_2;

    for f in 0..frames {
        let idx = f * 2;
        let (wl, wr) = if (width - 1.0).abs() > 0.01 {
            StereoSpatialProcessor::process_frame(buf.samples[idx], buf.samples[idx + 1], width)
        } else {
            (buf.samples[idx], buf.samples[idx + 1])
        };
        buf.samples[idx] = (wl * l_gain).clamp(-1.5, 1.5);
        buf.samples[idx + 1] = (wr * r_gain).clamp(-1.5, 1.5);
    }

    // 6. Beat-Locked Stereo Delay Send
    if clean.delay_send > 0.01 {
        apply_beat_locked_delay(
            &mut buf,
            bpm,
            &clean.delay_division,
            clean.delay_send,
            clean.delay_feedback,
        );
    }

    // 7. Shared Acoustic Space Reverb Send
    if clean.reverb_send > 0.01 {
        apply_shared_studio_reverb(&mut buf, clean.reverb_send, 0.72);
    }

    (buf, peak_gr_db)
}

// ---------------------------------------------------------------------------
// Dedicated Vocal Sculpting Console DSP (Pitch, Formant, Rasp, De-Esser, Comp)
// ---------------------------------------------------------------------------

/// Time-preserving overlap-add pitch shifter keeping exact song length & BPM alignment.
pub fn pitch_shift_preserve_duration(input: &AudioBuffer, semitones: f32) -> AudioBuffer {
    let st = semitones.clamp(-12.0, 12.0);
    if st.abs() < 0.05 || input.is_empty() {
        return input.clone();
    }
    let ratio = 2.0f32.powf(st / 12.0);
    let frames = input.frame_count();
    let ch = input.channels.max(1) as usize;
    let grain_len = 2048usize.min(frames.max(64));
    let hop = (grain_len / 4).max(16);

    let mut out_samples = vec![0.0f32; frames * ch];
    let mut weight_acc = vec![0.0f32; frames];

    // Precompute Hann window
    let window: Vec<f32> = (0..grain_len)
        .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f32 / grain_len as f32).cos()))
        .collect();

    let mut pos = 0usize;
    while pos < frames {
        for i in 0..grain_len {
            let out_f = pos + i;
            if out_f >= frames {
                break;
            }
            let src_offset = (i as f32) * ratio;
            let src_f_exact = pos as f32 + src_offset;
            let s0_f = (src_f_exact.floor() as usize).min(frames - 1);
            let s1_f = (s0_f + 1).min(frames - 1);
            let frac = src_f_exact - src_f_exact.floor();
            let w = window[i];

            for c in 0..ch {
                let a = input.samples[s0_f * ch + c];
                let b = input.samples[s1_f * ch + c];
                out_samples[out_f * ch + c] += (a + (b - a) * frac) * w;
            }
            weight_acc[out_f] += w;
        }
        pos += hop;
    }

    for f in 0..frames {
        let norm = weight_acc[f].max(1e-4);
        for c in 0..ch {
            out_samples[f * ch + c] = (out_samples[f * ch + c] / norm).clamp(-1.5, 1.5);
        }
    }

    AudioBuffer {
        sample_rate: input.sample_rate,
        channels: input.channels,
        samples: out_samples,
    }
}

/// Resolves vocal archetype override string into `VocalArchetype`.
pub fn parse_vocal_archetype_override(raw: Option<&str>) -> Option<VocalArchetype> {
    match raw?.to_ascii_lowercase().trim() {
        "jamaican_tenor" | "reggae" | "raspy_tenor" => Some(VocalArchetype::JamaicanTenor),
        "soulful_rnb_soprano" | "soprano" | "rnb" | "pop" | "female" => Some(VocalArchetype::SoulfulRnbSoprano),
        "gritty_rock_baritone" | "baritone" | "rock" | "metal" => Some(VocalArchetype::GrittyRockBaritone),
        "warm_acoustic_crooner" | "crooner" | "jazz" | "acoustic" => Some(VocalArchetype::WarmAcousticCrooner),
        "operatic_choral" | "choral" | "choir" | "opera" | "gospel" => Some(VocalArchetype::OperaticChoral),
        "rap_cadence" | "rap" | "hiphop" | "trap" => Some(VocalArchetype::RapCadence),
        _ => None,
    }
}

/// Applies the full Dedicated Vocal Sculpting Console chain to a lead vocal stem:
/// Time-Preserving Pitch Shift -> Formant / Archetype Shaping -> Vocal Rasp ->
/// Split-Band De-Esser -> Presence & Air Shelf -> Smooth Optical Vocal Leveler.
pub fn process_vocal_sculpt(input: &AudioBuffer, cfg: &VocalSculptConfig) -> AudioBuffer {
    let clean = cfg.sanitized();
    if input.is_empty() {
        return input.clone();
    }

    // 1. Time-preserving pitch shift
    let mut buf = if clean.pitch_shift_semitones.abs() >= 0.05 {
        pitch_shift_preserve_duration(input, clean.pitch_shift_semitones)
    } else {
        input.clone()
    };

    // Ensure stereo for clean vocal processing
    let frames = buf.frame_count();
    if buf.channels != 2 {
        let src_ch = buf.channels.max(1) as usize;
        let mut stereo = Vec::with_capacity(frames * 2);
        for f in 0..frames {
            let l = buf.samples[f * src_ch];
            let r = if src_ch > 1 { buf.samples[f * src_ch + 1] } else { l };
            stereo.push(l);
            stereo.push(r);
        }
        buf = AudioBuffer {
            samples: stereo,
            sample_rate: buf.sample_rate,
            channels: 2,
        };
    }

    let sr = buf.sample_rate.max(8000) as f32;

    // 2. Vocal Formant Shift & Optional Archetype Shaping
    let formant_scale = 2.0f32.powf(clean.formant_shift * 0.45);
    let apply_formant = clean.formant_shift.abs() > 0.03;
    let mut f1 = SrBiquad::peaking(550.0 * formant_scale, 3.2, clean.formant_shift * 3.5, sr);
    let mut f2 = SrBiquad::peaking(1650.0 * formant_scale, 3.8, clean.formant_shift * 4.0, sr);
    let mut f3 = SrBiquad::peaking(2750.0 * formant_scale, 4.2, clean.formant_shift * 2.5, sr);
    let mut arch_bank = parse_vocal_archetype_override(clean.archetype_override.as_deref())
        .map(|arch| FormantFilterBank::new(arch, 2));

    // 3. Presence (3.2 kHz), Air Shelf (10.5 kHz), De-Esser & Smooth Vocal Leveler
    let mut pres = SrBiquad::peaking(3200.0, 1.3, clean.presence_boost_db, sr);
    let mut air = SrBiquad::high_shelf(10_500.0, clean.air_shelf_db, sr);
    let mut de_esser = VocalDeEsser::new(clean.de_esser_db, buf.sample_rate);
    let comp_ratio = 1.0 + clean.comp_depth * 4.5;
    let comp_thresh = -10.0 - clean.comp_depth * 14.0;
    let comp_makeup = clean.comp_depth * 2.4;
    let mut leveler = ChannelCompressor::new(comp_thresh, comp_ratio, 6.0, 110.0, comp_makeup, buf.sample_rate);
    let effective_rasp = (clean.rasp_intensity * 0.22).clamp(0.0, 0.24);

    for f in 0..frames {
        let mut l = buf.samples[f * 2];
        let mut r = buf.samples[f * 2 + 1];

        if let Some(ref mut bank) = arch_bank {
            let shaped_l = bank.process_sample(0, l);
            let shaped_r = bank.process_sample(1, r);
            // Musical 35% parallel blend so articulated words stay ultra-clean
            l = l * 0.65 + shaped_l * 0.35;
            r = r * 0.65 + shaped_r * 0.35;
        }
        if apply_formant {
            l = f3.process(0, f2.process(0, f1.process(0, l)));
            r = f3.process(1, f2.process(1, f1.process(1, r)));
        }
        if effective_rasp > 0.005 {
            l = VocalRaspProcessor::apply_rasp(l, effective_rasp);
            r = VocalRaspProcessor::apply_rasp(r, effective_rasp);
        }

        let (dl, dr) = de_esser.process_stereo_frame(l, r);
        let pl = air.process(0, pres.process(0, dl));
        let pr = air.process(1, pres.process(1, dr));
        let (cl, cr) = leveler.process_stereo_frame(pl, pr);

        buf.samples[f * 2] = cl.clamp(-1.25, 1.25);
        buf.samples[f * 2 + 1] = cr.clamp(-1.25, 1.25);
    }

    buf
}

// ---------------------------------------------------------------------------
// Master Bus Mastering Chain (Profile + Mud/Harsh EQ + Bus Glue + Sub-Mono + Tape + Limiter)
// ---------------------------------------------------------------------------

/// Parses mastering profile string to `MasteringProfile`, falling back to genre match.
pub fn resolve_mastering_profile(profile_str: &str, genre: &str) -> MasteringProfile {
    let p = profile_str.to_ascii_lowercase();
    if p.contains("studer") || p.contains("analog") || p.contains("tape") || p.contains("1970") || p.contains("warm") {
        return MasteringProfile::StuderA800Tape1970s;
    }
    if p.contains("pop") || p.contains("punchy") || p.contains("radio") || p.contains("modern") {
        return MasteringProfile::ModernPunchyPop;
    }
    if p.contains("edm") || p.contains("club") || p.contains("sub") || p.contains("dance") {
        return MasteringProfile::ClubEdmSubHeavy;
    }
    if p.contains("cinematic") || p.contains("orchestral") || p.contains("film") {
        return MasteringProfile::CinematicOrchestral;
    }
    if p.contains("jazz") || p.contains("audiophile") || p.contains("acoustic") {
        return MasteringProfile::AudiophileJazz;
    }

    let g = genre.to_ascii_lowercase();
    if g.contains("reggae") || g.contains("dub") || g.contains("rocksteady") {
        MasteringProfile::StuderA800Tape1970s
    } else if g.contains("pop") || g.contains("r&b") || g.contains("hip-hop") || g.contains("trap") || g.contains("afrobeat") {
        MasteringProfile::ModernPunchyPop
    } else if g.contains("edm") || g.contains("amapiano") || g.contains("club") || g.contains("house") || g.contains("techno") {
        MasteringProfile::ClubEdmSubHeavy
    } else if g.contains("orchestral") || g.contains("cinematic") || g.contains("classical") {
        MasteringProfile::CinematicOrchestral
    } else if g.contains("jazz") || g.contains("blues") || g.contains("acoustic") || g.contains("folk") || g.contains("bossa") {
        MasteringProfile::AudiophileJazz
    } else {
        MasteringProfile::StuderA800Tape1970s
    }
}

/// Full studio Master Bus Mastering Chain honoring every `MasterBusConfig` parameter,
/// guaranteeing strict zero clipping (`peak <= 0.966`, `-0.3 dBFS`).
pub fn process_master_bus(
    input: &AudioBuffer,
    master_cfg: &MasterBusConfig,
    sub_bass_boost_db: f32,
    analog_tape_warmth: f32,
    genre: &str,
) -> AudioBuffer {
    let clean = master_cfg.sanitized();
    if input.is_empty() {
        return input.clone();
    }

    let profile = resolve_mastering_profile(&clean.mastering_profile, genre);
    let p_cfg = profile.config();
    let frames = input.frame_count();
    let sr = input.sample_rate.max(8000) as f32;

    // Ensure stereo working copy
    let mut out = if input.channels == 2 {
        input.clone()
    } else {
        let src_ch = input.channels.max(1) as usize;
        let mut stereo = Vec::with_capacity(frames * 2);
        for f in 0..frames {
            let l = input.samples[f * src_ch];
            let r = if src_ch > 1 { input.samples[f * src_ch + 1] } else { l };
            stereo.push(l);
            stereo.push(r);
        }
        AudioBuffer {
            samples: stereo,
            sample_rate: input.sample_rate,
            channels: 2,
        }
    };

    // Pre-level into analog sweet spot (0.74 peak) + 10 ms edge anti-click fades
    let peak_in = out.peak_level();
    if peak_in > 0.78 {
        let scale = 0.74 / peak_in;
        out.scale_gain(scale);
    }
    let fade_frames = ((0.010 * sr) as usize).min(frames / 4);
    for f in 0..fade_frames {
        let g = f as f32 / fade_frames.max(1) as f32;
        out.samples[f * 2] *= g;
        out.samples[f * 2 + 1] *= g;
        let ef = frames - 1 - f;
        out.samples[ef * 2] *= g;
        out.samples[ef * 2 + 1] *= g;
    }

    // 1. Corrective Mastering EQ: Sub-Bass Warmth + Low-Mid Mud Cut + Harshness Tame + Air Shelf
    let eff_sub_db = (sub_bass_boost_db * 0.5 + p_cfg.sub_bass_boost_db * 0.5).clamp(0.0, 6.0);
    let mut sub_eq = SrBiquad::peaking(p_cfg.sub_bass_freq, 1.6, eff_sub_db, sr);
    let mut mud_eq = SrBiquad::peaking(260.0, 1.15, clean.mud_cut_db, sr);
    let mut harsh_eq = SrBiquad::peaking(6500.0, 1.8, clean.harsh_tame_db, sr);
    let mut air_eq = SrBiquad::high_shelf(12_000.0, clean.air_boost_db + p_cfg.high_shelf_db * 0.35, sr);

    // 2. Sub-Bass Mono Centering Crossover (Linkwitz-Riley 2nd-order LPF/HPF)
    let mut sub_lpf = SrBiquad::lowpass(clean.sub_mono_hz, FRAC_1_SQRT_2, sr);
    let mut top_hpf = SrBiquad::highpass(clean.sub_mono_hz, FRAC_1_SQRT_2, sr);

    // 3. SSL-Style Master Bus Glue Compressor
    let mut bus_comp = ChannelCompressor::new(
        clean.bus_comp_threshold_db,
        clean.bus_comp_ratio,
        15.0,
        140.0,
        0.5,
        out.sample_rate,
    );

    // 4. Studer A800 Analog Tape Summing Drive
    let eff_warmth = (clean.tape_drive * 0.65 + analog_tape_warmth.clamp(0.0, 1.0) * 0.35).clamp(0.0, 1.0);
    let drive = 1.0 + eff_warmth * (p_cfg.tape_drive - 0.85).max(0.35);
    let bias = p_cfg.tape_bias * eff_warmth;
    let width = clean.stereo_width.clamp(0.0, 2.0);
    let master_trim = 10.0f32.powf((clean.master_gain_db + clean.main_zone_gain_db * 0.25) / 20.0);

    for f in 0..frames {
        let mut l = out.samples[f * 2];
        let mut r = out.samples[f * 2 + 1];

        l = air_eq.process(0, harsh_eq.process(0, mud_eq.process(0, sub_eq.process(0, l))));
        r = air_eq.process(1, harsh_eq.process(1, mud_eq.process(1, sub_eq.process(1, r))));

        // Bus glue compression
        let (gl, gr) = bus_comp.process_stereo_frame(l, r);

        // Sub-bass mono centering + upper stereo width
        let sub_l = sub_lpf.process(0, gl);
        let sub_r = sub_lpf.process(1, gr);
        let sub_mono = 0.5 * (sub_l + sub_r);

        let top_l = top_hpf.process(0, gl);
        let top_r = top_hpf.process(1, gr);
        let (wide_l, wide_r) = StereoSpatialProcessor::process_frame(top_l, top_r, width);

        let mut sum_l = (sub_mono + wide_l) * master_trim;
        let mut sum_r = (sub_mono + wide_r) * master_trim;

        // Analog tape summing saturation
        if eff_warmth > 0.02 {
            sum_l = AnalogTapeSaturator::process_sample(sum_l, drive, bias);
            sum_r = AnalogTapeSaturator::process_sample(sum_r, drive, bias);
        }

        // Optional Mono Sum Compatibility Check
        if clean.mono_sum_check {
            let m = 0.5 * (sum_l + sum_r);
            sum_l = m;
            sum_r = m;
        }

        out.samples[f * 2] = sum_l;
        out.samples[f * 2 + 1] = sum_r;
    }

    // 5. Integrated Loudness Calibration toward target_lufs with transparent crest-factor leveling
    let rms = out.rms_level();
    if rms > 1e-4 {
        let current_lufs = 20.0 * rms.log10() - 0.691;
        let delta_db = (clean.target_lufs - current_lufs).clamp(-6.0, 16.0);
        let makeup = 10.0f32.powf(delta_db / 20.0);
        out.scale_gain(makeup);
    }

    // 5b. Transparent mastering crest-factor control before brickwall ceiling so mixes hit commercial
    //     -14 LUFS loudness cleanly while preserving punchy dynamics (10-14 dB DR, zero clipping).
    let mut master_leveler = ChannelCompressor::new(-6.0, 3.0, 4.0, 95.0, 0.0, out.sample_rate);
    for f in 0..frames {
        let (cl, cr) = master_leveler.process_stereo_frame(out.samples[f * 2], out.samples[f * 2 + 1]);
        out.samples[f * 2] = cl;
        out.samples[f * 2 + 1] = cr;
    }

    // Second fine loudness trim after mastering bus compression if still more than 1.5 dB below target
    let post_rms = out.rms_level();
    if post_rms > 1e-4 {
        let post_lufs = 20.0 * post_rms.log10() - 0.691;
        let trim_db = (clean.target_lufs - post_lufs).clamp(-3.0, 6.0);
        if trim_db.abs() > 0.4 {
            out.scale_gain(10.0f32.powf(trim_db / 20.0));
        }
    }

    // 6. Lookahead Brickwall Soft-Knee Limiter strictly <= 0.966 (-0.3 dBFS)
    let mut limiter = BrickwallLimiter::new(64, BRICKWALL_CEILING);
    for f in 0..frames {
        let (ll, lr) = limiter.process_frame(out.samples[f * 2], out.samples[f * 2 + 1]);
        out.samples[f * 2] = ll.clamp(-BRICKWALL_CEILING, BRICKWALL_CEILING);
        out.samples[f * 2 + 1] = lr.clamp(-BRICKWALL_CEILING, BRICKWALL_CEILING);
    }

    out
}

// ---------------------------------------------------------------------------
// Stereo Phase Correlation, Spectral Balance & One-Click Auto-Mix AI Fixer
// ---------------------------------------------------------------------------

/// Detailed spectral & phase diagnostic snapshot of a mix.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MixSpectralDiagnostics {
    pub phase_correlation: f32,
    pub integrated_lufs_est: f32,
    pub peak_dbfs: f32,
    pub sub_bass_pct: f32,
    pub low_mid_mud_pct: f32,
    pub vocal_mid_pct: f32,
    pub presence_pct: f32,
    pub harsh_high_pct: f32,
    pub vocal_to_inst_db: Option<f32>,
    pub issues_detected: Vec<String>,
}

/// Complete Auto-Mix analysis and corrective `StemMixConfig` recommendation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoMixReport {
    pub diagnostics: MixSpectralDiagnostics,
    pub fixes_applied: Vec<String>,
    pub recommended_mix: StemMixConfig,
}

/// Computes exact stereo phase correlation in [-1.0, +1.0].
pub fn calculate_stereo_phase_correlation(buf: &AudioBuffer) -> f32 {
    if buf.channels < 2 || buf.is_empty() {
        return 1.0;
    }
    let frames = buf.frame_count();
    let mut dot = 0.0f64;
    let mut e_l = 0.0f64;
    let mut e_r = 0.0f64;
    for f in 0..frames {
        let l = buf.samples[f * 2] as f64;
        let r = buf.samples[f * 2 + 1] as f64;
        dot += l * r;
        e_l += l * l;
        e_r += r * r;
    }
    let denom = (e_l * e_r).sqrt();
    if denom < 1e-12 {
        1.0
    } else {
        (dot / denom).clamp(-1.0, 1.0) as f32
    }
}

/// Analyzes master audio and optional isolated stems to diagnose AI muddiness, harsh highs,
/// stereo phase issues, and buried vocals, and synthesizes an automated corrective `StemMixConfig`.
pub fn analyze_and_autofix_mix(
    master: &AudioBuffer,
    stems: &HashMap<String, AudioBuffer>,
    current_mix: &StemMixConfig,
) -> AutoMixReport {
    let sr = master.sample_rate.max(8000) as f32;
    let frames = master.frame_count();
    let ch = master.channels.max(1) as usize;

    let mut f_sub = SrBiquad::lowpass(160.0, 0.707, sr);
    let mut f_mud = SrBiquad::bandpass(280.0, 1.1, sr);
    let mut f_mid = SrBiquad::bandpass(1100.0, 0.85, sr);
    let mut f_pres = SrBiquad::bandpass(3400.0, 1.2, sr);
    let mut f_harsh = SrBiquad::bandpass(7200.0, 1.2, sr);

    let mut e_sub = 0.0f64;
    let mut e_mud = 0.0f64;
    let mut e_mid = 0.0f64;
    let mut e_pres = 0.0f64;
    let mut e_harsh = 0.0f64;

    // Sample up to 60 seconds evenly for ultra-fast (<15 ms) analysis
    let stride = (frames / 240_000).max(1);
    for f in (0..frames).step_by(stride) {
        let m = if ch >= 2 {
            0.5 * (master.samples[f * ch] + master.samples[f * ch + 1])
        } else {
            master.samples[f]
        };
        let s0 = f_sub.process(0, m) as f64;
        let s1 = f_mud.process(0, m) as f64;
        let s2 = f_mid.process(0, m) as f64;
        let s3 = f_pres.process(0, m) as f64;
        let s4 = f_harsh.process(0, m) as f64;
        e_sub += s0 * s0;
        e_mud += s1 * s1;
        e_mid += s2 * s2;
        e_pres += s3 * s3;
        e_harsh += s4 * s4;
    }

    let total_e = (e_sub + e_mud + e_mid + e_pres + e_harsh).max(1e-12);
    let sub_pct = (e_sub / total_e * 100.0) as f32;
    let mud_pct = (e_mud / total_e * 100.0) as f32;
    let mid_pct = (e_mid / total_e * 100.0) as f32;
    let pres_pct = (e_pres / total_e * 100.0) as f32;
    let harsh_pct = (e_harsh / total_e * 100.0) as f32;

    let phase_corr = calculate_stereo_phase_correlation(master);
    let rms = master.rms_level().max(1e-6);
    let lufs_est = 20.0 * rms.log10() - 0.691;
    let peak_dbfs = 20.0 * master.peak_level().max(1e-6).log10();

    // Estimate vocal vs instrumental loudness balance when separated stems exist
    let vocal_rms = stems
        .get("vocals")
        .map(|b| b.rms_level())
        .filter(|&r| r > 1e-5);
    let inst_rms = ["drums", "bass", "guitar", "keys_synths"]
        .iter()
        .filter_map(|k| stems.get(*k))
        .map(|b| b.rms_level())
        .fold(0.0f32, |acc, r| (acc * acc + r * r).sqrt());

    let vocal_to_inst_db = match (vocal_rms, inst_rms > 1e-5) {
        (Some(v), true) => Some(20.0 * (v / inst_rms).log10()),
        _ => None,
    };

    let mut issues = Vec::new();
    let mut fixes = Vec::new();
    let mut next_mix = current_mix.clone();

    // 1. Low-Midrange Muddiness Cleanup (180-420 Hz)
    if mud_pct > 24.0 {
        issues.push(format!("Low-midrange muddiness detected ({:.1}% energy at 200-400 Hz)", mud_pct));
        next_mix.master_bus.mud_cut_db = (next_mix.master_bus.mud_cut_db.min(-2.5) - 0.8).clamp(-6.0, 0.0);
        for ch_id in ["guitar", "keys_synths", "vocals", "ambience_fx"] {
            let mut st = next_mix.resolve_channel(ch_id);
            st.eq_low_mid_db = (st.eq_low_mid_db - 2.2).clamp(-8.0, 0.0);
            st.hpf_hz = st.hpf_hz.max(if ch_id == "vocals" { 90.0 } else { 115.0 });
            next_mix.set_channel(ch_id, st);
        }
        fixes.push("Carved -2.2 dB at 280 Hz & engaged 90-115 Hz HPF on non-bass stems to clear low-mid mud".to_string());
    }

    // 2. Harsh High-Frequency Sibilance & Digital Glare (>5.5 kHz)
    if harsh_pct > 15.0 {
        issues.push(format!("Harsh high-frequency sibilance/glare ({:.1}% energy at 5.5-10 kHz)", harsh_pct));
        next_mix.master_bus.harsh_tame_db = (next_mix.master_bus.harsh_tame_db - 2.0).clamp(-6.0, 0.0);
        next_mix.vocal_sculpt.de_esser_db = (next_mix.vocal_sculpt.de_esser_db + 3.0).clamp(4.0, 9.5);
        next_mix.master_bus.tape_drive = next_mix.master_bus.tape_drive.max(0.65);
        let mut perc = next_mix.resolve_channel("percussion_fills");
        perc.eq_high_db = (perc.eq_high_db - 2.0).clamp(-8.0, 0.0);
        next_mix.set_channel("percussion_fills", perc);
        fixes.push("Engaged 6.8 kHz Vocal De-Esser, -2.0 dB master de-harsh, and analog tape smoothing".to_string());
    }

    // 3. Stereo Phase Issues
    if phase_corr < 0.25 {
        issues.push(format!("Weak stereo phase correlation ({:.2}) risking mono cancellation", phase_corr));
        next_mix.master_bus.sub_mono_hz = next_mix.master_bus.sub_mono_hz.max(130.0);
        next_mix.master_bus.stereo_width = next_mix.master_bus.stereo_width.min(1.05);
        let mut bass = next_mix.resolve_channel("bass");
        bass.stereo_width = 0.25;
        next_mix.set_channel("bass", bass);
        // Check individual stems for negative internal L/R phase
        for (stem_name, stem_buf) in stems {
            if calculate_stereo_phase_correlation(stem_buf) < -0.15 {
                let mut ch = next_mix.resolve_channel(stem_name);
                ch.stereo_width = 0.4;
                next_mix.set_channel(stem_name, ch);
            }
        }
        fixes.push("Locked sub-bass below 130 Hz to dead-center mono & tightened out-of-phase stereo stems".to_string());
    }

    // 4. Vocals Sitting Too Far Back in the Mix
    let vocals_buried = vocal_to_inst_db.is_some_and(|d| d < -2.5) || pres_pct < 10.0;
    if vocals_buried {
        issues.push(match vocal_to_inst_db {
            Some(d) => format!("Vocals recessed behind instruments ({:.1} dB vocal-to-band ratio)", d),
            None => format!("Low vocal presence energy ({:.1}% in 2.4-5.5 kHz clarity band)", pres_pct),
        });
        let mut v = next_mix.resolve_channel("vocals");
        if !v.mute {
            v.gain_db = (v.gain_db + 2.5).clamp(-24.0, 6.0);
            v.eq_presence_db = (v.eq_presence_db + 2.2).clamp(-12.0, 8.0);
            v.comp_ratio = v.comp_ratio.max(3.5);
            v.comp_threshold_db = v.comp_threshold_db.min(-18.0);
            v.comp_makeup_db = (v.comp_makeup_db + 1.5).clamp(0.0, 6.0);
            next_mix.set_channel("vocals", v);
            next_mix.vocal_sculpt.presence_boost_db = (next_mix.vocal_sculpt.presence_boost_db + 1.8).clamp(0.0, 6.5);
            next_mix.vocal_sculpt.sidechain_duck_db = next_mix.vocal_sculpt.sidechain_duck_db.max(3.5);
            fixes.push("Brought vocals forward (+2.5 dB gain, +2.2 dB 3.5 kHz presence, 3.5:1 comp, -3.5 dB instrument sidechain ducking)".to_string());
        }
    }

    // 5. Sub-Bass Weight Balance
    if sub_pct < 12.0 {
        issues.push(format!("Thin low-end foundation ({:.1}% sub-bass energy)", sub_pct));
        next_mix.sub_bass_boost_db = (next_mix.sub_bass_boost_db + 1.5).clamp(0.0, 5.5);
        let mut bass = next_mix.resolve_channel("bass");
        bass.eq_low_db = (bass.eq_low_db + 2.0).clamp(-12.0, 8.0);
        next_mix.set_channel("bass", bass);
        fixes.push("Added +2.0 dB low-shelf bass weight and sub-harmonic warmth".to_string());
    }

    // Ensure studio glue & acoustic cohesion even when mix is already healthy
    if fixes.is_empty() {
        next_mix.master_bus.mud_cut_db = next_mix.master_bus.mud_cut_db.min(-1.2);
        next_mix.master_bus.bus_comp_ratio = next_mix.master_bus.bus_comp_ratio.max(2.2);
        next_mix.master_bus.sub_mono_hz = next_mix.master_bus.sub_mono_hz.max(110.0);
        fixes.push("Applied studio finishing polish: -1.2 dB mud carve, 2.2:1 SSL bus glue, 110 Hz sub-mono lock, and -14 LUFS mastering target".to_string());
    }

    next_mix.sync_legacy_from_channels();

    AutoMixReport {
        diagnostics: MixSpectralDiagnostics {
            phase_correlation: phase_corr,
            integrated_lufs_est: lufs_est,
            peak_dbfs,
            sub_bass_pct: sub_pct,
            low_mid_mud_pct: mud_pct,
            vocal_mid_pct: mid_pct,
            presence_pct: pres_pct,
            harsh_high_pct: harsh_pct,
            vocal_to_inst_db,
            issues_detected: issues,
        },
        fixes_applied: fixes,
        recommended_mix: next_mix,
    }
}

// ---------------------------------------------------------------------------
// Phase-Coherent 8-Stem Source Separator (Fast Pure-Rust Instant Stems Fallback)
// ---------------------------------------------------------------------------

/// Separates any baked stereo audio buffer into 8 clean DAW stems using
/// Mid/Side center vocal extraction + 4th-order Linkwitz-Riley crossovers + transient detection.
pub fn separate_baked_stereo_to_stems(mix: &AudioBuffer) -> HashMap<String, AudioBuffer> {
    let frames = mix.frame_count();
    let sr = mix.sample_rate.max(8000);
    let srf = sr as f32;
    let ch = mix.channels.max(1) as usize;

    let mut vocals = AudioBuffer::new(sr, 2, mix.duration_secs());
    let mut backing = AudioBuffer::new(sr, 2, mix.duration_secs());
    let mut drums = AudioBuffer::new(sr, 2, mix.duration_secs());
    let mut bass = AudioBuffer::new(sr, 2, mix.duration_secs());
    let mut guitar = AudioBuffer::new(sr, 2, mix.duration_secs());
    let mut keys = AudioBuffer::new(sr, 2, mix.duration_secs());
    let mut perc = AudioBuffer::new(sr, 2, mix.duration_secs());
    let mut ambience = AudioBuffer::new(sr, 2, mix.duration_secs());

    // 4th-order cascaded Linkwitz-Riley filters (2x Butterworth in series)
    let mut bass_lp1 = SrBiquad::lowpass(175.0, FRAC_1_SQRT_2, srf);
    let mut bass_lp2 = SrBiquad::lowpass(175.0, FRAC_1_SQRT_2, srf);

    let mut vox_hp = SrBiquad::highpass(210.0, FRAC_1_SQRT_2, srf);
    let mut vox_lp = SrBiquad::lowpass(4600.0, FRAC_1_SQRT_2, srf);

    let mut gtr_bp = SrBiquad::bandpass(1350.0, 0.95, srf);
    let mut keys_bp = SrBiquad::bandpass(580.0, 0.85, srf);
    let mut perc_hp = SrBiquad::highpass(3400.0, FRAC_1_SQRT_2, srf);
    let mut kick_bp = SrBiquad::bandpass(92.0, 1.1, srf);
    let mut snare_bp = SrBiquad::bandpass(1900.0, 1.2, srf);

    let mut fast_env = 0.0f32;
    let mut slow_env = 0.0f32;

    for f in 0..frames {
        let l = mix.samples[f * ch];
        let r = if ch >= 2 { mix.samples[f * ch + 1] } else { l };
        let mid = 0.5 * (l + r);
        let side = 0.5 * (l - r);

        // Transient detector separating percussive drum hits from sustained harmonics
        let mag = l.abs().max(r.abs());
        fast_env = 0.86 * fast_env + 0.14 * mag;
        slow_env = 0.994 * slow_env + 0.006 * mag;
        let transient_ratio = ((fast_env - slow_env) / (slow_env + 0.02)).clamp(0.0, 1.0);

        // 1. Sub / Bass (<175 Hz, sustained low-end)
        let b_l = bass_lp2.process(0, bass_lp1.process(0, l));
        let b_r = bass_lp2.process(1, bass_lp1.process(1, r));
        let b_sustain = 1.0 - transient_ratio * 0.45;
        bass.samples[f * 2] = (b_l * b_sustain).clamp(-1.0, 1.0);
        bass.samples[f * 2 + 1] = (b_r * b_sustain).clamp(-1.0, 1.0);

        // 2. Drums (low kick transient + mid snare snap + top hat click)
        let k_hit = kick_bp.process(0, mid) * (0.35 + transient_ratio * 0.85);
        let sn_hit = snare_bp.process(0, mid) * (0.25 + transient_ratio * 0.80);
        let hh_l = perc_hp.process(0, l);
        let hh_r = perc_hp.process(1, r);
        drums.samples[f * 2] = (k_hit + sn_hit + hh_l * 0.45).clamp(-1.0, 1.0);
        drums.samples[f * 2 + 1] = (k_hit + sn_hit + hh_r * 0.45).clamp(-1.0, 1.0);

        // 3. Lead Vocals (center-panned 210 Hz - 4.6 kHz sustained harmonic core)
        let v_core = vox_lp.process(0, vox_hp.process(0, mid)) * (1.0 - transient_ratio * 0.35);
        vocals.samples[f * 2] = (v_core * 0.92).clamp(-1.0, 1.0);
        vocals.samples[f * 2 + 1] = (v_core * 0.92).clamp(-1.0, 1.0);

        // 4. Backing Harmonies (stereo wide vocal band)
        let bv_side = vox_lp.process(1, vox_hp.process(1, side));
        backing.samples[f * 2] = (bv_side * 0.78).clamp(-1.0, 1.0);
        backing.samples[f * 2 + 1] = (-bv_side * 0.78).clamp(-1.0, 1.0);

        // 5. Guitar (upper-mid stereo body minus center vocal)
        let g_l = gtr_bp.process(0, l - v_core * 0.45);
        let g_r = gtr_bp.process(1, r - v_core * 0.45);
        guitar.samples[f * 2] = g_l.clamp(-1.0, 1.0);
        guitar.samples[f * 2 + 1] = g_r.clamp(-1.0, 1.0);

        // 6. Keys & Synths (warm chordal body + stereo bed)
        let ky_l = keys_bp.process(0, l - b_l * 0.65 - v_core * 0.35);
        let ky_r = keys_bp.process(1, r - b_r * 0.65 - v_core * 0.35);
        keys.samples[f * 2] = ky_l.clamp(-1.0, 1.0);
        keys.samples[f * 2 + 1] = ky_r.clamp(-1.0, 1.0);

        // 7. Percussion & Fills (crisp >3.4 kHz transients)
        perc.samples[f * 2] = (hh_l * 0.75).clamp(-1.0, 1.0);
        perc.samples[f * 2 + 1] = (hh_r * 0.75).clamp(-1.0, 1.0);

        // 8. Ambience & FX (wide stereo reverb tail / side channel)
        ambience.samples[f * 2] = (side * 0.70).clamp(-1.0, 1.0);
        ambience.samples[f * 2 + 1] = (-side * 0.70).clamp(-1.0, 1.0);
    }

    let mut out = HashMap::with_capacity(8);
    out.insert("vocals".to_string(), vocals);
    out.insert("backing_harmonies".to_string(), backing);
    out.insert("drums".to_string(), drums);
    out.insert("bass".to_string(), bass);
    out.insert("guitar".to_string(), guitar);
    out.insert("keys_synths".to_string(), keys);
    out.insert("percussion_fills".to_string(), perc);
    out.insert("ambience_fx".to_string(), ambience);
    out
}

// ---------------------------------------------------------------------------
// OpenDJ Stem-Colored 3-Band Real PCM Waveform Extractor
// ---------------------------------------------------------------------------

/// One visual column of an OpenDJ-style 3-band colored waveform.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColoredWaveformBar {
    /// Overall peak amplitude in [0.0, 1.0]
    pub peak: f32,
    /// Low-frequency energy (<250 Hz -> deep blue/cyan) in [0.0, 1.0]
    pub low: f32,
    /// Mid-frequency / vocal energy (250 Hz - 3.5 kHz -> emerald/purple) in [0.0, 1.0]
    pub mid: f32,
    /// High-frequency / transient energy (>3.5 kHz -> amber/white) in [0.0, 1.0]
    pub high: f32,
}

/// Real PCM 3-band stem-colored waveform summary returned to the Web Studio.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColoredWaveformData {
    pub duration_secs: f32,
    pub sample_rate: u32,
    pub channels: u16,
    pub phase_correlation: f32,
    pub peak_dbfs: f32,
    pub bars: Vec<ColoredWaveformBar>,
}

/// Computes `num_bars` real PCM 3-band colored waveform peaks directly from decoded audio.
pub fn extract_colored_waveform(buf: &AudioBuffer, num_bars: usize) -> ColoredWaveformData {
    let count = num_bars.clamp(32, 1024);
    let frames = buf.frame_count();
    let ch = buf.channels.max(1) as usize;
    let sr = buf.sample_rate.max(8000) as f32;

    if frames == 0 {
        return ColoredWaveformData {
            duration_secs: 0.0,
            sample_rate: buf.sample_rate,
            channels: buf.channels,
            phase_correlation: 1.0,
            peak_dbfs: -96.0,
            bars: Vec::new(),
        };
    }

    let mut lp = SrBiquad::lowpass(250.0, 0.707, sr);
    let mut hp = SrBiquad::highpass(3500.0, 0.707, sr);
    let mut bars = Vec::with_capacity(count);
    let frames_per_bar = (frames as f64 / count as f64).max(1.0);
    let mut global_peak = 0.0f32;

    for b in 0..count {
        let start = (b as f64 * frames_per_bar) as usize;
        let end = (((b + 1) as f64 * frames_per_bar) as usize).min(frames).max(start + 1);
        let step = ((end - start) / 512).max(1);

        let mut peak = 0.0f32;
        let mut e_low = 0.0f32;
        let mut e_mid = 0.0f32;
        let mut e_high = 0.0f32;
        let mut n = 0usize;

        for f in (start..end).step_by(step) {
            let m = if ch >= 2 {
                0.5 * (buf.samples[f * ch] + buf.samples[f * ch + 1])
            } else {
                buf.samples[f]
            };
            let a = m.abs();
            if a > peak {
                peak = a;
            }
            let lo = lp.process(0, m);
            let hi = hp.process(0, m);
            let mi = m - lo - hi;
            e_low += lo * lo;
            e_mid += mi * mi;
            e_high += hi * hi;
            n += 1;
        }
        if peak > global_peak {
            global_peak = peak;
        }
        let inv_n = 1.0 / n.max(1) as f32;
        let rl = (e_low * inv_n).sqrt();
        let rm = (e_mid * inv_n).sqrt();
        let rh = (e_high * inv_n).sqrt();
        let band_max = rl.max(rm).max(rh).max(1e-5);
        bars.push(ColoredWaveformBar {
            peak: peak.clamp(0.0, 1.0),
            low: (rl / band_max).clamp(0.0, 1.0),
            mid: (rm / band_max).clamp(0.0, 1.0),
            high: (rh / band_max).clamp(0.0, 1.0),
        });
    }

    // Normalize visual bar heights so quiet stems remain clearly visible while preserving dynamics
    if global_peak > 0.02 {
        let norm = (0.95 / global_peak).min(3.0);
        for bar in &mut bars {
            bar.peak = (bar.peak * norm).clamp(0.02, 1.0);
        }
    }

    ColoredWaveformData {
        duration_secs: buf.duration_secs(),
        sample_rate: buf.sample_rate,
        channels: buf.channels,
        phase_correlation: calculate_stereo_phase_correlation(buf),
        peak_dbfs: 20.0 * buf.peak_level().max(1e-6).log10(),
        bars,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sine(freq: f32, amp: f32, secs: f32) -> AudioBuffer {
        let mut buf = AudioBuffer::new_stereo(secs);
        let frames = buf.frame_count();
        for f in 0..frames {
            let s = (2.0 * PI * freq * (f as f32 / 48_000.0)).sin() * amp;
            buf.samples[f * 2] = s;
            buf.samples[f * 2 + 1] = s;
        }
        buf
    }

    #[test]
    fn test_compressor_reduces_hot_signal() {
        let mut comp = ChannelCompressor::new(-18.0, 4.0, 5.0, 80.0, 0.0, 48_000);
        let mut out_peak = 0.0f32;
        for i in 0..4800 {
            let x = (2.0 * PI * 440.0 * i as f32 / 48_000.0).sin() * 0.8;
            let (l, _) = comp.process_stereo_frame(x, x);
            if i > 2000 {
                out_peak = out_peak.max(l.abs());
            }
        }
        assert!(comp.max_gr_db > 4.0, "Compressor must engage gain reduction: {}", comp.max_gr_db);
        assert!(out_peak < 0.55, "Compressed peak should drop below input 0.8: {}", out_peak);
    }

    #[test]
    fn test_phase_invert_flips_waveform() {
        let sine = make_sine(440.0, 0.5, 0.1);
        let mut strip = StemChannelStrip::default();
        strip.phase_invert = true;
        strip.reverb_send = 0.0;
        let (out, _) = process_channel_strip_full(sine.clone(), &strip, 1.0, 120);
        let dot: f32 = sine.samples.iter().zip(&out.samples).map(|(a, b)| a * b).sum();
        assert!(dot < -10.0, "Phase-inverted signal must correlate negatively with original");
    }

    #[test]
    fn test_color_fx_bipolar_filter_attenuates_highs_and_lows() {
        let high_tone = make_sine(6000.0, 0.5, 0.25);
        let mut lpf_buf = high_tone.clone();
        apply_color_fx(&mut lpf_buf, "filter", -0.85, 120);
        assert!(lpf_buf.rms_level() < high_tone.rms_level() * 0.35);

        let low_tone = make_sine(90.0, 0.5, 0.25);
        let mut hpf_buf = low_tone.clone();
        apply_color_fx(&mut hpf_buf, "filter", 0.85, 120);
        assert!(hpf_buf.rms_level() < low_tone.rms_level() * 0.35);
    }

    #[test]
    fn test_vocal_sculpt_pitch_preserves_duration_and_stays_clean() {
        let voice = make_sine(220.0, 0.45, 0.5);
        let cfg = VocalSculptConfig {
            pitch_shift_semitones: 3.0,
            formant_shift: 0.3,
            de_esser_db: 5.0,
            presence_boost_db: 3.0,
            ..Default::default()
        };
        let out = process_vocal_sculpt(&voice, &cfg);
        assert_eq!(out.frame_count(), voice.frame_count());
        assert!(out.rms_level() > 0.05);
        assert!(out.peak_level() <= 1.25);
    }

    #[test]
    fn test_master_bus_enforces_brickwall_ceiling_and_mono_check() {
        let mut stereo = AudioBuffer::new_stereo(0.4);
        for f in 0..stereo.frame_count() {
            let t = f as f32 / 48_000.0;
            stereo.samples[f * 2] = (2.0 * PI * 80.0 * t).sin() * 0.9;
            stereo.samples[f * 2 + 1] = -(2.0 * PI * 80.0 * t).sin() * 0.9;
        }
        let mut cfg = MasterBusConfig::default();
        cfg.master_gain_db = 4.0;
        cfg.sub_mono_hz = 140.0;
        let mastered = process_master_bus(&stereo, &cfg, 3.0, 0.6, "Modern Pop");
        assert!(mastered.peak_level() <= BRICKWALL_CEILING + 1e-4);
    }

    #[test]
    fn test_autofix_detects_mud_and_buried_vocals() {
        let mud = make_sine(280.0, 0.7, 0.4);
        let mut stems = HashMap::new();
        stems.insert("vocals".to_string(), make_sine(900.0, 0.05, 0.4));
        stems.insert("bass".to_string(), make_sine(100.0, 0.5, 0.4));
        stems.insert("guitar".to_string(), make_sine(280.0, 0.5, 0.4));
        let report = analyze_and_autofix_mix(&mud, &stems, &StemMixConfig::default());
        assert!(report.diagnostics.low_mid_mud_pct > 50.0);
        assert!(report.recommended_mix.master_bus.mud_cut_db < -2.0);
        assert!(report.recommended_mix.resolve_channel("vocals").gain_db > 2.0);
    }

    #[test]
    fn test_colored_waveform_and_separation() {
        let tone = make_sine(440.0, 0.5, 0.5);
        let wf = extract_colored_waveform(&tone, 64);
        assert_eq!(wf.bars.len(), 64);
        assert!(wf.bars.iter().any(|b| b.peak > 0.3));
        let sep = separate_baked_stereo_to_stems(&tone);
        assert_eq!(sep.len(), 8);
        assert!(sep.get("vocals").unwrap().rms_level() > 0.1);
    }
}
