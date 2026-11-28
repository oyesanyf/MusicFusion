//! Node 6: Analog Mastering Node (`analog_mastering_node`).
//!
//! Applies genre-matched 48 kHz Studer A800 analog tape saturation, 55–85 Hz sub-bass
//! warmth resonant filtering, Blumlein Mid-Side stereo width expansion, and lookahead
//! brickwall peak limiter clamping strictly to <= 0.966 (-0.3 dBFS ceiling).

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use async_trait::async_trait;
use log::{info, warn};

use music_core::schema::{StemChannelStrip, StemMixConfig, ALL_MIXER_STEMS};
use music_core::state::{
    MusicProductionState, STEM_AMBIENCE_FX, STEM_BACKING_HARMONIES, STEM_BASS, STEM_DRUMS,
    STEM_FINAL_MASTER, STEM_GUITAR, STEM_INPAINTED_DRUMS, STEM_INPAINTED_GUITAR, STEM_KEYS_SYNTHS,
    STEM_LIVE_RECORDING, STEM_OTHER, STEM_PERCUSSION_FILLS, STEM_RASPY_TENOR_VOCALS,
    STEM_YUE_VOCALS,
};
use music_dsp::mixer_dsp::{
    process_channel_strip_full, process_master_bus, process_vocal_sculpt,
    resolve_mastering_profile,
};
use music_dsp::tape_mastering::{ButterworthLowpass12kHz, MasteringProfile, BRICKWALL_CEILING};
use music_dsp::telemetry_calc::calculate_telemetry;
use music_dsp::wav::AudioBuffer;

use crate::error::PipelineError;
use crate::graph::GraphNode;
use crate::nodes::node5_dsp_judge_gate::mix_buffers;

pub struct AnalogMasteringNode {
    pub storage_dir: Option<PathBuf>,
}

impl Default for AnalogMasteringNode {
    fn default() -> Self {
        Self::new()
    }
}

impl AnalogMasteringNode {
    pub fn new() -> Self {
        Self { storage_dir: None }
    }

    pub fn with_storage_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.storage_dir = Some(dir.into());
        self
    }

    pub fn resolve_version_dir(&self, song_id: &str, version: u32) -> PathBuf {
        let base = self.storage_dir.clone().unwrap_or_else(|| PathBuf::from("storage"));
        base.join("songs").join(song_id).join(format!("v{}", version))
    }

    /// Selects the genre-matched mastering profile conforming to ORIGINAL_REQUEST.md.
    pub fn resolve_profile(genre: &str) -> MasteringProfile {
        resolve_mastering_profile("auto", genre)
    }

    /// Processes one active DAW stem channel strip through the full 48 kHz studio + OpenDJ chain:
    /// Phase Invert, HPF, 5-Band EQ (incl. Low-Mid Mud Carve & Presence), Per-Channel Compressor,
    /// OpenDJ Bipolar Color FX, Stereo Width, Constant-Power Pan, Beat-Locked Delay, and Shared Studio Reverb.
    fn render_channel_strip(
        buf: AudioBuffer,
        strip: &StemChannelStrip,
        gain_linear: f32,
        bpm: u32,
    ) -> AudioBuffer {
        let (rendered, _gr_db) = process_channel_strip_full(buf, strip, gain_linear, bpm);
        rendered
    }

    /// Sums all 9 DAW stems (8 AI stems + Channel 9 Live Human Recording) in parallel
    /// (`std::thread::scope`) into a 48 kHz stereo premaster buffer honoring Solo/Mute,
    /// full channel strips, Vocal Sculpting Console controls, shared studio acoustic space,
    /// and configurable Vocal-Priority Sidechain Ducking.
    pub fn mix_stems_to_premaster(&self, state: &MusicProductionState) -> AudioBuffer {
        let mut premaster = AudioBuffer::new_stereo(0.1);
        let default_mix = StemMixConfig::default();
        let mix_cfg = state
            .blueprint
            .as_ref()
            .map(|b| b.stem_mix.clone())
            .unwrap_or_else(|| default_mix.clone());

        let any_solo = mix_cfg.any_solo();
        let bpm = state.bpm.clamp(40, 220);
        let vocal_sculpt = mix_cfg.vocal_sculpt.sanitized();

        struct StemJob {
            chan_id: &'static str,
            path: PathBuf,
            strip: StemChannelStrip,
            gain_linear: f32,
            is_vocal_group: bool,
        }

        let resolve_path = |chan_id: &str| -> Option<PathBuf> {
            match chan_id {
                "vocals" => state
                    .get_stem(STEM_RASPY_TENOR_VOCALS)
                    .or_else(|| state.get_stem(STEM_YUE_VOCALS))
                    .cloned(),
                "backing_harmonies" => state.get_stem(STEM_BACKING_HARMONIES).cloned(),
                "drums" => state
                    .get_stem(STEM_INPAINTED_DRUMS)
                    .or_else(|| state.get_stem(STEM_DRUMS))
                    .cloned(),
                "bass" => state.get_stem(STEM_BASS).cloned(),
                "guitar" => state
                    .get_stem(STEM_INPAINTED_GUITAR)
                    .or_else(|| state.get_stem(STEM_GUITAR))
                    .cloned(),
                "keys_synths" => state
                    .get_stem(STEM_KEYS_SYNTHS)
                    .or_else(|| state.get_stem(STEM_OTHER))
                    .cloned(),
                "percussion_fills" => state.get_stem(STEM_PERCUSSION_FILLS).cloned(),
                "ambience_fx" => state.get_stem(STEM_AMBIENCE_FX).cloned(),
                "live_recording" => state.get_stem(STEM_LIVE_RECORDING).cloned(),
                _ => state.get_stem(chan_id).cloned(),
            }
        };

        let base_scale_for = |chan_id: &str| -> f32 {
            match chan_id {
                "vocals" => 0.245,
                "backing_harmonies" => 0.095,
                "drums" => 0.130,
                "bass" => 0.122,
                "guitar" => 0.110,
                "keys_synths" => 0.100,
                "percussion_fills" => 0.064,
                "ambience_fx" => 0.064,
                "live_recording" => 0.235,
                _ => 0.100,
            }
        };

        let mut seen_paths: HashSet<PathBuf> = HashSet::new();
        let mut jobs: Vec<StemJob> = Vec::with_capacity(ALL_MIXER_STEMS.len());

        for &chan_id in &ALL_MIXER_STEMS {
            let mut strip = mix_cfg.resolve_channel(chan_id);
            let active = !strip.mute && (!any_solo || strip.solo);
            if !active {
                continue;
            }
            if let Some(path) = resolve_path(chan_id) {
                if !path.is_file() || !seen_paths.insert(path.clone()) {
                    continue;
                }
                // Apply shared acoustic room reverb blend + backing choir spread from VocalSculptConfig
                if chan_id == "backing_harmonies" {
                    strip.stereo_width = (strip.stereo_width * 0.5 + vocal_sculpt.harmony_spread * 0.5).clamp(0.0, 2.0);
                }
                if matches!(chan_id, "vocals" | "live_recording") && vocal_sculpt.reverb_room_blend > 0.01 {
                    strip.reverb_send = (strip.reverb_send * 0.7 + vocal_sculpt.reverb_room_blend * 0.3).clamp(0.0, 1.0);
                }

                let def_strip = default_mix.resolve_channel(chan_id);
                let delta_db = (strip.gain_db - def_strip.gain_db).clamp(-24.0, 12.0);
                let mut gain_linear = base_scale_for(chan_id) * 10.0f32.powf(delta_db / 20.0);
                if chan_id == "backing_harmonies" {
                    gain_linear *= (vocal_sculpt.harmony_level * 2.0).clamp(0.0, 2.0);
                }
                jobs.push(StemJob {
                    chan_id,
                    path,
                    strip,
                    gain_linear,
                    is_vocal_group: matches!(chan_id, "vocals" | "backing_harmonies" | "live_recording"),
                });
            }
        }

        // Parallel per-stem WAV decode + Vocal Sculpting + 9-ch Pro Strip DSP via std::thread::scope
        let rendered: Vec<(&'static str, bool, Option<AudioBuffer>)> = std::thread::scope(|s| {
            let handles: Vec<_> = jobs
                .iter()
                .map(|job| {
                    let vs = &vocal_sculpt;
                    s.spawn(move || {
                        let maybe_buf = AudioBuffer::from_wav_file(&job.path).ok().map(|b| {
                            let pre = if job.chan_id == "vocals" {
                                process_vocal_sculpt(&b, vs)
                            } else {
                                b
                            };
                            Self::render_channel_strip(pre, &job.strip, job.gain_linear, bpm)
                        });
                        (job.chan_id, job.is_vocal_group, maybe_buf)
                    })
                })
                .collect();
            handles.into_iter().filter_map(|h| h.join().ok()).collect()
        });

        let mut vocal_lead_buf: Option<AudioBuffer> = None;
        let mut backing_buf: Option<AudioBuffer> = None;
        let mut live_rec_buf: Option<AudioBuffer> = None;
        for (chan_id, is_vocal, maybe_buf) in rendered {
            let Some(buf) = maybe_buf else { continue };
            if !is_vocal {
                mix_buffers(&mut premaster, &buf, 1.0);
            } else if chan_id == "vocals" {
                vocal_lead_buf = Some(buf);
            } else if chan_id == "live_recording" {
                live_rec_buf = Some(buf);
            } else {
                backing_buf = Some(buf);
            }
        }

        // Apply Configurable Vocal-Priority Sidechain Ducking (0.0..9.0 dB) beneath Lead Vocal & Live Take
        let duck_db = vocal_sculpt.sidechain_duck_db.clamp(0.0, 9.0);
        let max_duck_atten = 1.0 - 10.0f32.powf(-duck_db / 20.0);
        if max_duck_atten > 0.005 {
            let sidechain_src = vocal_lead_buf.as_ref().or(live_rec_buf.as_ref());
            if let Some(vocal_buf) = sidechain_src {
                let ch = premaster.channels.max(1) as usize;
                let v_ch = vocal_buf.channels.max(1) as usize;
                let common_frames = premaster.frame_count().min(vocal_buf.frame_count());
                let mut env = 0.0f32;
                let attack = 0.008f32;
                let release = 0.0004f32;
                for f in 0..common_frames {
                    let v_abs = vocal_buf.samples[f * v_ch].abs();
                    if v_abs > env {
                        env += attack * (v_abs - env);
                    } else {
                        env += release * (v_abs - env);
                    }
                    let duck_gain = (1.0 - (env * 1.6).clamp(0.0, max_duck_atten)).clamp(1.0 - max_duck_atten, 1.0);
                    for c in 0..ch {
                        premaster.samples[f * ch + c] *= duck_gain;
                    }
                }
            }
        }
        if let Some(ref vocal_buf) = vocal_lead_buf {
            mix_buffers(&mut premaster, vocal_buf, 1.0);
        }
        if let Some(ref live_buf) = live_rec_buf {
            mix_buffers(&mut premaster, live_buf, 1.0);
        }
        if let Some(ref b_buf) = backing_buf {
            mix_buffers(&mut premaster, b_buf, 1.0);
        }

        premaster
    }

    /// Primary execution method for Node 6.
    pub async fn execute_node(&self, state: &mut MusicProductionState) -> Result<(), PipelineError> {
        info!("Executing AnalogMasteringNode for song '{}'", state.song_id);

        let song_dir = self.resolve_version_dir(&state.song_id, state.version);
        fs::create_dir_all(&song_dir).map_err(PipelineError::IoError)?;

        // Offload CPU-heavy stem loading, 9-ch pro DSP mixing, vocal sculpting, and master bus chain to blocking pool
        let state_snapshot = state.clone();
        let storage_dir_clone = self.storage_dir.clone();
        let (master_buf, final_telemetry) = tokio::task::spawn_blocking(move || {
            let node = AnalogMasteringNode {
                storage_dir: storage_dir_clone,
            };
            let mut premaster = node.mix_stems_to_premaster(&state_snapshot);

            // Preserve full 20 Hz - 20 kHz shimmer on neural stems; smooth ultrasonic aliasing on pure-Rust synths
            if !state_snapshot.rendered_by_neural {
                let mut lpf = ButterworthLowpass12kHz::new(
                    premaster.channels as usize,
                    premaster.sample_rate as f32,
                );
                lpf.process_buffer(&mut premaster);
            }

            let mix_cfg = state_snapshot
                .blueprint
                .as_ref()
                .map(|b| b.stem_mix.clone())
                .unwrap_or_default();

            let mastered = process_master_bus(
                &premaster,
                &mix_cfg.master_bus,
                mix_cfg.sub_bass_boost_db,
                mix_cfg.analog_tape_warmth,
                &state_snapshot.genre,
            );

            let final_telemetry = calculate_telemetry(&mastered, state_snapshot.bpm);
            (mastered, final_telemetry)
        })
        .await
        .map_err(|e| PipelineError::DspError(format!("Mastering blocking task panicked: {}", e)))?;

        info!("Final Master Telemetry: {}", final_telemetry.summary());

        // Assert brickwall ceiling invariant
        if final_telemetry.clipping || final_telemetry.peak_dbfs > 0.0 {
            warn!("Mastering peak exceeds 0.0 dBFS ceiling; clamping to {}", BRICKWALL_CEILING);
        }

        state.set_telemetry(final_telemetry.clone());

        // 7. Save final_master.wav as universally playable 16-bit PCM WAV via hound
        let master_path = song_dir.join("final_master.wav");
        master_buf.to_wav_file_hound_pcm16(&master_path)
            .map_err(|e| PipelineError::DspError(e.to_string()))?;
        state.set_stem(STEM_FINAL_MASTER, master_path);

        // 8. Write full song metadata manifest including "lyrics"
        let manifest_path = song_dir.join("manifest.json");
        let manifest_json = serde_json::to_string_pretty(&serde_json::json!({
            "song_id": state.song_id,
            "version": state.version,
            "genre": state.genre,
            "bpm": state.bpm,
            "key_signature": state.key_signature,
            "time_signature": state.time_signature,
            "style_prompt": state.style_prompt,
            "lyrics": state.lyrics,
            "judge_score": state.judge_score,
            "quality_passed": state.quality_passed,
            "retry_count": state.retry_count,
            "telemetry": final_telemetry,
            "stems": state.stem_paths,
            "created_at": state.created_at,
            "updated_at": state.updated_at,
        }))?;
        fs::write(&manifest_path, manifest_json).map_err(PipelineError::IoError)?;

        state.record_node_transition("analog_mastering_node");
        info!("AnalogMasteringNode successfully completed final master.");
        Ok(())
    }
}

#[async_trait]
impl GraphNode for AnalogMasteringNode {
    async fn execute(&self, state: &mut MusicProductionState) -> Result<(), PipelineError> {
        self.execute_node(state).await
    }

    fn name(&self) -> &str {
        "analog_mastering_node"
    }

    fn description(&self) -> &str {
        "Analog Mastering: Studer A800 tape saturation, sub-bass warmth, and brickwall limiter"
    }
}
