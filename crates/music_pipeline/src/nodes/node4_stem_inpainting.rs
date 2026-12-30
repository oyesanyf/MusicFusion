//! Node 4: Virtuoso Stem Inpainting Node (`virtuoso_stem_inpainting_node`).
//!
//! Decomposes accompaniment into 4 stems (drums, bass, guitar, other) and
//! inplants a 16-bar soaring wah guitar solo and polyrhythmic Nyabinghi drum fills
//! using sample-accurate BPM grid-locked crossfading.

use std::fs;
use std::path::PathBuf;
use async_trait::async_trait;
use log::info;

use music_core::state::{
    MusicProductionState, STEM_AMBIENCE_FX, STEM_BACKING_HARMONIES, STEM_BASS, STEM_DRAFT_GROOVE,
    STEM_DRUMS, STEM_GUITAR, STEM_INPAINTED_DRUMS, STEM_INPAINTED_GUITAR, STEM_KEYS_SYNTHS,
    STEM_OTHER, STEM_PERCUSSION_FILLS, STEM_RASPY_TENOR_VOCALS, STEM_YUE_INSTRUMENTALS,
    STEM_YUE_VOCALS,
};
use music_dsp::crossfader::splice_stem;
use music_dsp::guitar_wah::synthesize_lead_solo;
use music_dsp::groove_synth::UniversalDrumSynthesizer;
use music_dsp::wav::{AudioBuffer, WavBitDepth};
use music_fusion::memory::{PipelineStageKind, SystemMemory};

use crate::error::PipelineError;
use crate::graph::GraphNode;

/// Direct Form II Transposed biquad filter for stem band splitting.
#[derive(Debug, Clone)]
struct StemFilter {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    states: Vec<[f32; 2]>,
}

impl StemFilter {
    fn lowpass(fc: f32, q: f32, channels: usize, sample_rate: f32) -> Self {
        let w0 = 2.0 * std::f32::consts::PI * fc / sample_rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w = w0.cos();
        let b0 = (1.0 - cos_w) / 2.0;
        let b1 = 1.0 - cos_w;
        let b2 = (1.0 - cos_w) / 2.0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w;
        let a2 = 1.0 - alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            states: vec![[0.0, 0.0]; channels],
        }
    }

    fn bandpass(fc: f32, q: f32, channels: usize, sample_rate: f32) -> Self {
        let w0 = 2.0 * std::f32::consts::PI * fc / sample_rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w = w0.cos();
        let b0 = alpha;
        let b1 = 0.0;
        let b2 = -alpha;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w;
        let a2 = 1.0 - alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            states: vec![[0.0, 0.0]; channels],
        }
    }

    fn highpass(fc: f32, q: f32, channels: usize, sample_rate: f32) -> Self {
        let w0 = 2.0 * std::f32::consts::PI * fc / sample_rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w = w0.cos();
        let b0 = (1.0 + cos_w) / 2.0;
        let b1 = -(1.0 + cos_w);
        let b2 = (1.0 + cos_w) / 2.0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w;
        let a2 = 1.0 - alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            states: vec![[0.0, 0.0]; channels],
        }
    }

    #[inline]
    fn process_sample(&mut self, ch: usize, x: f32) -> f32 {
        if ch >= self.states.len() {
            return x;
        }
        let s = &mut self.states[ch];
        let y = self.b0 * x + s[0];
        s[0] = self.b1 * x - self.a1 * y + s[1];
        s[1] = self.b2 * x - self.a2 * y;
        y
    }
}

pub struct VirtuosoStemInpaintingNode {
    pub storage_dir: Option<PathBuf>,
}

impl Default for VirtuosoStemInpaintingNode {
    fn default() -> Self {
        Self::new()
    }
}

impl VirtuosoStemInpaintingNode {
    pub fn new() -> Self {
        Self { storage_dir: None }
    }

    pub fn with_storage_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.storage_dir = Some(dir.into());
        self
    }

    pub fn resolve_stems_dir(&self, song_id: &str, version: u32) -> PathBuf {
        let base = self.storage_dir.clone().unwrap_or_else(|| PathBuf::from("storage"));
        base.join("songs").join(song_id).join(format!("v{}", version)).join("stems")
    }

    /// Performs pure-Rust 4-stem band separation from the accompaniment buffer.
    pub fn separate_stems_pure_rust(
        &self,
        mix: &AudioBuffer,
    ) -> (AudioBuffer, AudioBuffer, AudioBuffer, AudioBuffer) {
        let channels = mix.channels as usize;
        let frames = mix.frame_count();
        let sr = mix.sample_rate as f32;

        let mut drums = AudioBuffer::new(mix.sample_rate, mix.channels, mix.duration_secs());
        let mut bass = AudioBuffer::new(mix.sample_rate, mix.channels, mix.duration_secs());
        let mut guitar = AudioBuffer::new(mix.sample_rate, mix.channels, mix.duration_secs());
        let mut other = AudioBuffer::new(mix.sample_rate, mix.channels, mix.duration_secs());

        // 1. Bass filter: Lowpass at 220 Hz
        let mut bass_filter = StemFilter::lowpass(220.0, 0.707, channels, sr);
        // 2. Guitar filter: Bandpass 250 Hz - 3500 Hz (center 1200 Hz)
        let mut guitar_bp = StemFilter::bandpass(1200.0, 1.2, channels, sr);
        // 3. Drums: Wide-band percussion filter covering low punch (80-220 Hz),
        // mid percussion snap/body (400-2500 Hz), and high sizzle (> 2500 Hz)
        let mut drums_punch = StemFilter::bandpass(120.0, 1.0, channels, sr);
        let mut drums_mid = StemFilter::bandpass(1100.0, 1.2, channels, sr);
        let mut drums_hp = StemFilter::highpass(2500.0, 0.707, channels, sr);

        for f in 0..frames {
            for c in 0..channels {
                let s = mix.samples[f * channels + c];
                let b = bass_filter.process_sample(c, s) * 1.1;
                let g = guitar_bp.process_sample(c, s) * 0.95;
                let d_punch = drums_punch.process_sample(c, s);
                let d_mid = drums_mid.process_sample(c, s);
                let d_high = drums_hp.process_sample(c, s);
                let d = (d_punch * 0.65 + d_mid * 0.55 + d_high * 0.85).clamp(-1.0, 1.0) * 0.9;
                let o = (s - (b * 0.6 + g * 0.6 + d * 0.6)).clamp(-1.0, 1.0) * 0.85;

                bass.samples[f * channels + c] = b.clamp(-1.0, 1.0);
                guitar.samples[f * channels + c] = g.clamp(-1.0, 1.0);
                drums.samples[f * channels + c] = d.clamp(-1.0, 1.0);
                other.samples[f * channels + c] = o;
            }
        }

        (drums, bass, guitar, other)
    }

    /// Resolves the solo start bar from the arrangement blueprint or default.
    pub fn resolve_solo_start_bar(&self, state: &MusicProductionState) -> u32 {
        if let Some(bp) = &state.blueprint {
            let mut bar_acc = 0;
            for section in &bp.sections {
                let tag_lower = section.display_label.to_ascii_lowercase();
                if tag_lower.contains("solo") || tag_lower.contains("interlude") {
                    return bar_acc;
                }
                bar_acc += section.bars;
            }
        }
        16 // Default to bar 16
    }

    /// Primary execution method for Node 4.
    pub async fn execute_node(&self, state: &mut MusicProductionState) -> Result<(), PipelineError> {
        info!("Executing VirtuosoStemInpaintingNode for song '{}'", state.song_id);

        let stems_dir = self.resolve_stems_dir(&state.song_id, state.version);
        fs::create_dir_all(&stems_dir).map_err(PipelineError::IoError)?;

        // 1. Locate base instrumental buffer
        let inst_path = state.get_stem(STEM_YUE_INSTRUMENTALS)
            .or_else(|| state.get_stem("draft_groove"))
            .cloned();

        let base_inst = if let Some(p) = inst_path {
            AudioBuffer::from_wav_file(&p).unwrap_or_else(|_| AudioBuffer::new_stereo(30.0))
        } else {
            AudioBuffer::new_stereo(30.0)
        };

        // 2. Neural vs Pure-Rust 4-stem separation (preserving neural stems intact)
        let memory = SystemMemory::detect_live();
        let use_dsp = memory.should_use_dsp(PipelineStageKind::Stage4Inpainting, &state.engine_mode);

        let load_existing_stem = |key: &str| -> Option<AudioBuffer> {
            state
                .get_stem(key)
                .and_then(|p| AudioBuffer::from_wav_file(p).ok())
        };

        let (mut drums_buf, mut bass_buf, mut guitar_buf, mut other_buf) =
            if state.rendered_by_neural {
                if let (Some(d), Some(b), Some(g), Some(o)) = (
                    load_existing_stem(STEM_DRUMS),
                    load_existing_stem(STEM_BASS),
                    load_existing_stem(STEM_GUITAR),
                    load_existing_stem(STEM_OTHER),
                ) {
                    (d, b, g, o)
                } else if !use_dsp && !state.is_pure_rust() {
                    let uv_bridge = crate::python_bridge::UvBridge::new();
                    let py = uv_bridge
                        .bootstrap_environment(&PathBuf::from(".venv"))
                        .ok()
                        .or_else(crate::python_bridge::UvBridge::detect_host_python);
                    let mut demucs_loaded = None;
                    if let (Some(py_bin), Some(ref src_path)) = (py, state.get_stem(STEM_YUE_INSTRUMENTALS)) {
                        let sep_script = music_fusion::hf_model_discovery::resolve_worker_script(
                            "workers/separate_and_inpaint.py",
                        );
                        if sep_script.is_file() {
                            if let Ok(stems) = uv_bridge
                                .run_separate_and_inpaint(&py_bin, &sep_script, src_path, &stems_dir, 240)
                                .await
                            {
                                let find_stem = |k: &str| {
                                    stems
                                        .iter()
                                        .find(|(name, _)| name == k)
                                        .and_then(|(_, p)| AudioBuffer::from_wav_file(p).ok())
                                };
                                if let (Some(d), Some(b), Some(g), Some(o)) = (
                                    find_stem("drums"),
                                    find_stem("bass"),
                                    find_stem("guitar"),
                                    find_stem("other"),
                                ) {
                                    demucs_loaded = Some((d, b, g, o));
                                }
                            }
                        }
                    }
                    demucs_loaded.unwrap_or_else(|| self.separate_stems_pure_rust(&base_inst))
                } else {
                    self.separate_stems_pure_rust(&base_inst)
                }
            } else if let (Some(b), Some(g), Some(k)) = (
                load_existing_stem(STEM_BASS),
                load_existing_stem(STEM_GUITAR),
                load_existing_stem(STEM_KEYS_SYNTHS),
            ) {
                // Preserve genuinely discrete genre-matched instrument stems synthesized by Node 2!
                let d = load_existing_stem(STEM_DRAFT_GROOVE)
                    .unwrap_or_else(|| self.separate_stems_pure_rust(&base_inst).0);
                (d, b, g, k)
            } else {
                self.separate_stems_pure_rust(&base_inst)
            };

        let dur_secs = base_inst.duration_secs();
        let sr = base_inst.sample_rate;
        let root_hz = crate::nodes::node2_groove_yue::GrooveAndYueSynthesisNode::parse_key_signature_root_hz(&state.key_signature);
        let genre_low = state.genre.to_ascii_lowercase();
        let prompt_low = state.style_prompt.to_ascii_lowercase();
        let is_reggae_style = genre_low.contains("reggae")
            || genre_low.contains("dub")
            || genre_low.contains("roots")
            || genre_low.contains("ska")
            || genre_low.contains("rocksteady");

        let (inpainted_guitar, inpainted_drums) = if state.rendered_by_neural {
            // Preserve high-fidelity neural stems without injecting Reggae DSP synths/wah solos
            (guitar_buf.clone(), drums_buf.clone())
        } else {
            if is_reggae_style {
                let discrete_bass = music_dsp::groove_synth::DubSubBass::new(sr).synthesize(dur_secs, state.bpm);
                let discrete_guitar = music_dsp::guitar_wah::synthesize_reggae_skank_track(dur_secs, sr, state.bpm);
                let discrete_organ = music_dsp::groove_synth::HammondOrganBubble::new(sr).synthesize(dur_secs, state.bpm, root_hz);

                for i in 0..bass_buf.samples.len().min(discrete_bass.samples.len()) {
                    bass_buf.samples[i] = (bass_buf.samples[i] * 0.30 + discrete_bass.samples[i] * 0.80).clamp(-0.95, 0.95);
                }
                for i in 0..guitar_buf.samples.len().min(discrete_guitar.samples.len()) {
                    guitar_buf.samples[i] = (guitar_buf.samples[i] * 0.30 + discrete_guitar.samples[i] * 0.80).clamp(-0.95, 0.95);
                }
                for i in 0..other_buf.samples.len().min(discrete_organ.samples.len()) {
                    other_buf.samples[i] = (other_buf.samples[i] * 0.30 + discrete_organ.samples[i] * 0.80).clamp(-0.95, 0.95);
                }
            }

            if let Some(groove_path) = state.get_stem(STEM_DRAFT_GROOVE)
                .or_else(|| state.get_stem("draft_groove"))
                .cloned()
            {
                if let Ok(groove_buf) = AudioBuffer::from_wav_file(&groove_path) {
                    let g_frames = groove_buf.frame_count();
                    let g_chans = groove_buf.channels as usize;
                    let d_frames = drums_buf.frame_count();
                    let d_chans = drums_buf.channels as usize;
                    let blend_frames = d_frames.min(g_frames);
                    for f in 0..blend_frames {
                        for c in 0..d_chans {
                            let gc = c.min(g_chans - 1);
                            let s_d = drums_buf.samples[f * d_chans + c];
                            let s_g = groove_buf.samples[f * g_chans + gc];
                            drums_buf.samples[f * d_chans + c] = (s_d * 0.35 + s_g * 0.85).clamp(-1.0, 1.0);
                        }
                    }
                }
            }

            let total_bars = ((base_inst.duration_secs() * state.bpm as f32) / (4.0 * 60.0)).floor() as u32;
            let mut start_bar = self.resolve_solo_start_bar(state);
            if total_bars > 1 && start_bar >= total_bars {
                start_bar = total_bars / 2;
            }
            let solo_bars = if total_bars > start_bar {
                (total_bars - start_bar).clamp(2, 16)
            } else {
                4
            };

            let wants_guitar_solo = is_reggae_style
                || prompt_low.contains("guitar solo")
                || prompt_low.contains("rock")
                || prompt_low.contains("blues");

            let inpainted_g = if wants_guitar_solo {
                let mut solo_lead = synthesize_lead_solo(solo_bars, state.bpm, &state.key_signature);
                let samples_per_bar = ((60.0 / state.bpm.max(40) as f32) * 4.0 * sr as f32).round() as usize;
                let solo_start_frame = (start_bar as usize) * samples_per_bar;
                let g_chans = guitar_buf.channels as usize;
                for f in 0..solo_lead.frame_count() {
                    let base_f = solo_start_frame + f;
                    if base_f < guitar_buf.frame_count() {
                        for c in 0..solo_lead.channels as usize {
                            let gc = c.min(g_chans - 1);
                            let rhythm_val = guitar_buf.samples[base_f * g_chans + gc];
                            let lead_val = solo_lead.samples[f * solo_lead.channels as usize + c];
                            solo_lead.samples[f * solo_lead.channels as usize + c] =
                                (lead_val * 0.78 + rhythm_val * 0.65).clamp(-0.95, 0.95);
                        }
                    }
                }
                splice_stem(&guitar_buf, &solo_lead, start_bar, state.bpm, 4)
            } else {
                guitar_buf.clone()
            };

            let solo_duration = (solo_bars as f32 * 4.0 * 60.0) / state.bpm.max(40) as f32;
            let drum_fills = UniversalDrumSynthesizer::generate_groove(&state.genre, state.bpm, solo_duration);
            let mut inpainted_d = splice_stem(&drums_buf, &drum_fills, start_bar, state.bpm, 4);

            // Apply musical section dynamics to drums on non-Reggae songs:
            // softer intro pickup (0-7%) and atmospheric Bridge drop-back (76-89%) so sections breathe!
            if !is_reggae_style && dur_secs >= 20.0 {
                let d_frames = inpainted_d.frame_count();
                let d_ch = inpainted_d.channels.max(1) as usize;
                for f in 0..d_frames {
                    let frac = f as f32 / d_frames.max(1) as f32;
                    let gain = if frac < 0.06 {
                        0.28 + (frac / 0.06) * 0.55
                    } else if (0.76..0.89).contains(&frac) {
                        // Dramatic bridge pullback ("Let the drums drop back...")
                        0.22
                    } else if frac >= 0.93 {
                        ((1.0 - frac) / 0.07).clamp(0.0, 1.0)
                    } else if (0.36..0.64).contains(&frac) {
                        1.08 // Full chorus punch
                    } else {
                        0.84 // Intimate verse pocket
                    };
                    for c in 0..d_ch {
                        inpainted_d.samples[f * d_ch + c] =
                            (inpainted_d.samples[f * d_ch + c] * gain).clamp(-0.96, 0.96);
                    }
                }
            }
            (inpainted_g, inpainted_d)
        };

        // Derive complementary 8-channel DAW stems for full WebAudio console control
        let keys_synths_buf = other_buf.clone();
        let mut percussion_fills_buf = AudioBuffer::new(sr, inpainted_drums.channels, dur_secs);
        let mut perc_hp = StemFilter::highpass(3600.0, 0.707, inpainted_drums.channels as usize, sr as f32);
        let d_ch = inpainted_drums.channels.max(1) as usize;
        for f in 0..inpainted_drums.frame_count().min(percussion_fills_buf.frame_count()) {
            for c in 0..d_ch {
                let x = inpainted_drums.samples[f * d_ch + c];
                percussion_fills_buf.samples[f * d_ch + c] = (perc_hp.process_sample(c, x) * 0.55).clamp(-0.95, 0.95);
            }
        }

        // Preserve Node 2's genuine stereo atmospheric ambience_fx stem when already synthesized!
        let ambience_fx_buf = if let Some(existing_amb) = load_existing_stem(STEM_AMBIENCE_FX) {
            existing_amb
        } else {
            let mut derived_amb = AudioBuffer::new(sr, other_buf.channels, dur_secs);
            let o_ch = other_buf.channels.max(1) as usize;
            for f in 0..other_buf.frame_count().min(derived_amb.frame_count()) {
                if o_ch >= 2 {
                    let l = other_buf.samples[f * o_ch];
                    let r = other_buf.samples[f * o_ch + 1];
                    let side = (l - r) * 0.65;
                    derived_amb.samples[f * o_ch] = side.clamp(-0.95, 0.95);
                    derived_amb.samples[f * o_ch + 1] = (-side).clamp(-0.95, 0.95);
                } else {
                    derived_amb.samples[f] = (other_buf.samples[f] * 0.30).clamp(-0.95, 0.95);
                }
            }
            derived_amb
        };

        let vocal_ref = state
            .get_stem(STEM_RASPY_TENOR_VOCALS)
            .or_else(|| state.get_stem(STEM_YUE_VOCALS))
            .and_then(|p| AudioBuffer::from_wav_file(p).ok());
        let mut backing_harmonies_buf = AudioBuffer::new(sr, 2, dur_secs);
        if let Some(vbuf) = vocal_ref {
            let v_ch = vbuf.channels.max(1) as usize;
            // Extract genuine stereo-side vocal harmony & lush room shimmer (zero inverted-phase comb slapback on mono verses!)
            for f in 0..vbuf.frame_count().min(backing_harmonies_buf.frame_count()) {
                let vl = vbuf.samples[f * v_ch];
                let vr = vbuf.samples[f * v_ch + (1 % v_ch)];
                let side = (vl - vr) * 0.65;
                backing_harmonies_buf.samples[f * 2] = side.clamp(-0.92, 0.92);
                backing_harmonies_buf.samples[f * 2 + 1] = (-side).clamp(-0.92, 0.92);
            }
        }

        // Write all stems to disk and register in state
        let p_drums = stems_dir.join("drums.wav");
        let p_bass = stems_dir.join("bass.wav");
        let p_guitar = stems_dir.join("guitar.wav");
        let p_other = stems_dir.join("other.wav");
        let p_in_guitar = stems_dir.join("inpainted_guitar.wav");
        let p_in_drums = stems_dir.join("inpainted_drums.wav");
        let p_backing = stems_dir.join("backing_harmonies.wav");
        let p_keys = stems_dir.join("keys_synths.wav");
        let p_perc = stems_dir.join("percussion_fills.wav");
        let p_ambience = stems_dir.join("ambience_fx.wav");

        drums_buf.to_wav_file_with_format(&p_drums, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(e.to_string()))?;
        bass_buf.to_wav_file_with_format(&p_bass, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(e.to_string()))?;
        guitar_buf.to_wav_file_with_format(&p_guitar, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(e.to_string()))?;
        other_buf.to_wav_file_with_format(&p_other, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(e.to_string()))?;
        inpainted_guitar.to_wav_file_with_format(&p_in_guitar, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(e.to_string()))?;
        inpainted_drums.to_wav_file_with_format(&p_in_drums, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(e.to_string()))?;
        backing_harmonies_buf.to_wav_file_with_format(&p_backing, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(e.to_string()))?;
        keys_synths_buf.to_wav_file_with_format(&p_keys, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(e.to_string()))?;
        percussion_fills_buf.to_wav_file_with_format(&p_perc, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(e.to_string()))?;
        ambience_fx_buf.to_wav_file_with_format(&p_ambience, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(e.to_string()))?;

        state.set_stem(STEM_DRUMS, p_drums);
        state.set_stem(STEM_BASS, p_bass);
        state.set_stem(STEM_GUITAR, p_guitar);
        state.set_stem(STEM_OTHER, p_other);
        state.set_stem(STEM_INPAINTED_GUITAR, p_in_guitar);
        state.set_stem(STEM_INPAINTED_DRUMS, p_in_drums);
        state.set_stem(STEM_BACKING_HARMONIES, p_backing);
        state.set_stem(STEM_KEYS_SYNTHS, p_keys);
        state.set_stem(STEM_PERCUSSION_FILLS, p_perc);
        state.set_stem(STEM_AMBIENCE_FX, p_ambience);

        state.record_node_transition("virtuoso_stem_inpainting_node");
        info!("VirtuosoStemInpaintingNode completed successfully.");
        Ok(())
    }

    /// On-demand source separation of any baked stereo mix (AI track or uploaded audio)
    /// into all 8 editable DAW stems (`vocals`, `backing_harmonies`, `drums`, `bass`,
    /// `guitar`, `keys_synths`, `percussion_fills`, `ambience_fx`).
    /// Prefers neural Demucs (`htdemucs`) when available in non-pure-rust mode, with an
    /// immediate phase-coherent Linkwitz-Riley + Mid/Side Rust fallback.
    pub async fn separate_baked_track_on_demand(
        &self,
        state: &mut MusicProductionState,
        source_wav: &std::path::Path,
        prefer_neural: bool,
    ) -> Result<(String, Vec<String>), PipelineError> {
        let stems_dir = self.resolve_stems_dir(&state.song_id, state.version);
        fs::create_dir_all(&stems_dir).map_err(PipelineError::IoError)?;

        let mut backend_used = "rust_linkwitz_riley_ms".to_string();
        let mut created_keys: Vec<String> = Vec::new();

        if prefer_neural && !state.is_pure_rust() {
            let uv_bridge = crate::python_bridge::UvBridge::new();
            let py = uv_bridge
                .bootstrap_environment(&PathBuf::from(".venv"))
                .ok()
                .or_else(crate::python_bridge::UvBridge::detect_host_python);
            let sep_script =
                music_fusion::hf_model_discovery::resolve_worker_script("workers/separate_and_inpaint.py");
            if let Some(py_bin) = py {
                if sep_script.is_file() {
                    if let Ok(stems) = uv_bridge
                        .run_separate_and_inpaint(&py_bin, &sep_script, source_wav, &stems_dir, 240)
                        .await
                    {
                        for (k, p) in stems {
                            if p.is_file() {
                                if k == "vocals" {
                                    state.set_stem(STEM_RASPY_TENOR_VOCALS, p.clone());
                                    state.set_stem(STEM_YUE_VOCALS, p.clone());
                                } else if k == "other" {
                                    state.set_stem(STEM_KEYS_SYNTHS, p.clone());
                                    state.set_stem(STEM_OTHER, p.clone());
                                } else if k == "drums" {
                                    state.set_stem(STEM_DRUMS, p.clone());
                                    state.set_stem(STEM_INPAINTED_DRUMS, p.clone());
                                } else if k == "guitar" {
                                    state.set_stem(STEM_GUITAR, p.clone());
                                    state.set_stem(STEM_INPAINTED_GUITAR, p.clone());
                                } else {
                                    state.set_stem(&k, p.clone());
                                }
                                created_keys.push(k);
                            }
                        }
                        if created_keys.len() >= 4 {
                            backend_used = "htdemucs_neural".to_string();
                        }
                    }
                }
            }
        }

        // Fill any missing canonical stems (or perform full fast separation) using phase-coherent Rust separator
        if created_keys.len() < 8 {
            let src_path = source_wav.to_path_buf();
            let stems_dir_clone = stems_dir.clone();
            let separated_paths = tokio::task::spawn_blocking(move || -> Result<Vec<(String, PathBuf)>, PipelineError> {
                let mix_buf = AudioBuffer::from_wav_file(&src_path).map_err(|e| {
                    PipelineError::DspError(format!("Failed to read source audio {:?}: {}", src_path, e))
                })?;
                let separated = music_dsp::mixer_dsp::separate_baked_stereo_to_stems(&mix_buf);
                let mut written = Vec::with_capacity(separated.len());
                for (name, buf) in separated {
                    let fname = if name == "vocals" {
                        "raspy_tenor_vocals.wav".to_string()
                    } else {
                        format!("{}.wav", name)
                    };
                    let out_path = stems_dir_clone.join(fname);
                    buf.to_wav_file_with_format(&out_path, WavBitDepth::Pcm16)
                        .map_err(|e| PipelineError::DspError(e.to_string()))?;
                    written.push((name, out_path));
                }
                Ok(written)
            })
            .await
            .map_err(|e| PipelineError::DspError(format!("Stem separation panicked: {}", e)))??;

            for (name, p) in separated_paths {
                if created_keys.iter().any(|k| k == &name) {
                    continue;
                }
                match name.as_str() {
                    "vocals" => {
                        state.set_stem(STEM_RASPY_TENOR_VOCALS, p.clone());
                        state.set_stem(STEM_YUE_VOCALS, p.clone());
                    }
                    "drums" => {
                        state.set_stem(STEM_DRUMS, p.clone());
                        state.set_stem(STEM_INPAINTED_DRUMS, p.clone());
                    }
                    "guitar" => {
                        state.set_stem(STEM_GUITAR, p.clone());
                        state.set_stem(STEM_INPAINTED_GUITAR, p.clone());
                    }
                    "keys_synths" => {
                        state.set_stem(STEM_KEYS_SYNTHS, p.clone());
                        state.set_stem(STEM_OTHER, p.clone());
                    }
                    _ => {
                        state.set_stem(&name, p.clone());
                    }
                }
                created_keys.push(name);
            }
        }

        state.history.push(format!(
            "Source separation ({}) split track into {} editable stems",
            backend_used,
            created_keys.len()
        ));
        Ok((backend_used, created_keys))
    }
}

#[async_trait]
impl GraphNode for VirtuosoStemInpaintingNode {
    async fn execute(&self, state: &mut MusicProductionState) -> Result<(), PipelineError> {
        self.execute_node(state).await
    }

    fn name(&self) -> &str {
        "virtuoso_stem_inpainting_node"
    }

    fn description(&self) -> &str {
        "Virtuoso Stem Inpainting: 4-stem split, 16-bar wah solo and Nyabinghi drum fills"
    }
}
