//! Node 2: Groove and YuE Synthesis Node (`groove_and_yue_synthesis_node`).
//!
//! Responsibilities:
//! 1. Probes live hardware via `SystemMemory::detect_live()`.
//! 2. Stage 1: Drum & Rhythm Foundation:
//!    - Generates `draft_groove.wav` using `music_dsp::groove_synth::UniversalDrumSynthesizer::generate_groove`.
//!    - Supports all 7 canonical rhythm styles (One-Drop Reggae at 76 BPM, Steppers,
//!      Afrobeats/Amapiano, Four-on-the-Floor, Boom-Bap/Trap, Rock/Metal, Jazz/Orchestral).
//!    - Saves `draft_groove.wav` to `./storage/songs/<song_id>/v<version>/stems/draft_groove.wav`.
//! 3. Stage 2: YuE Multi-Track Vocal and Accompaniment Synthesis:
//!    - If GPU/HF mode: spawns external subprocess via `tokio::process::Command` with Windows
//!      `CREATE_NO_WINDOW` (0x08000000) and awaits clean termination to guarantee 100% VRAM reclamation.
//!    - If pure-Rust mode or on subprocess fallback: executes pure-Rust multi-stem harmonic renderer.
//!    - Emits `yue_vocals.wav` and `yue_instrumentals.wav`.
//! 4. Registers stems in `state.stem_paths` (`STEM_DRAFT_GROOVE`, `STEM_YUE_VOCALS`, `STEM_YUE_INSTRUMENTALS`).
//! 5. Records transition in `state.history`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use async_trait::async_trait;

use music_core::state::{
    MusicProductionState, STEM_AMBIENCE_FX, STEM_BASS, STEM_DRAFT_GROOVE, STEM_GUITAR,
    STEM_KEYS_SYNTHS, STEM_YUE_INSTRUMENTALS, STEM_YUE_VOCALS,
};
use music_dsp::groove_synth::UniversalDrumSynthesizer;
use music_dsp::wav::{AudioBuffer, WavBitDepth};
use music_fusion::memory::SystemMemory;

use crate::error::PipelineError;
use crate::graph::GraphNode;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Helper function to resolve the stems directory for a specific song version.
pub fn get_song_stems_dir(song_id: &str, version: u32) -> PathBuf {
    PathBuf::from(format!("storage/songs/{}/v{}/stems", song_id, version))
}

/// Node 2: Groove and YuE Synthesis Node.
#[derive(Debug, Clone)]
pub struct GrooveAndYueSynthesisNode {
    pub default_duration_secs: f32,
    pub max_duration_secs: Option<f32>,
    pub subprocess_timeout_secs: u64,
    pub storage_dir: Option<PathBuf>,
}

impl Default for GrooveAndYueSynthesisNode {
    fn default() -> Self {
        Self {
            default_duration_secs: 15.0, // Default 15s for efficient test / pipeline runs
            max_duration_secs: None,
            subprocess_timeout_secs: 600, // 10 minutes maximum for external heavy inference
            storage_dir: None,
        }
    }
}

impl GrooveAndYueSynthesisNode {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_duration(mut self, secs: f32) -> Self {
        self.default_duration_secs = secs.max(2.0);
        self
    }

    pub fn with_max_duration(mut self, secs: f32) -> Self {
        self.max_duration_secs = Some(secs.max(2.0));
        self
    }

    pub fn with_storage_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.storage_dir = Some(dir.into());
        self
    }

    pub fn resolve_stems_dir(&self, song_id: &str, version: u32) -> PathBuf {
        let base = self.storage_dir.clone().unwrap_or_else(|| PathBuf::from("storage"));
        base.join("songs").join(song_id).join(format!("v{}", version)).join("stems")
    }

    /// Primary execution method for Node 2.
    pub async fn execute_node(&self, state: &mut MusicProductionState) -> Result<(), PipelineError> {
        state.record_node_transition("groove_and_yue_synthesis_node");

        let stems_dir = self.resolve_stems_dir(&state.song_id, state.version);
        fs::create_dir_all(&stems_dir).map_err(PipelineError::IoError)?;

        // 1. Determine target duration from max override, blueprint, or default
        let duration_secs = if let Some(max_dur) = self.max_duration_secs {
            max_dur.max(2.0)
        } else if let Some(ref bp) = state.blueprint {
            let calc = bp.estimated_duration_secs() as f32;
            calc.clamp(2.0, 300.0)
        } else {
            self.default_duration_secs
        };

        // 2. Stage 1: Generate draft_groove.wav using pure-Rust Universal Drum Synthesizer
        let groove_buf = self.generate_draft_groove(state, duration_secs)?;
        let groove_path = stems_dir.join("draft_groove.wav");
        groove_buf.to_wav_file_with_format(&groove_path, WavBitDepth::Pcm16).map_err(|e| {
            PipelineError::DspError(format!("Failed to write draft_groove.wav: {}", e))
        })?;
        state.set_stem(STEM_DRAFT_GROOVE, groove_path.clone());
        log::info!("Node 2: Generated draft groove ({:.1}s) at {:?}", duration_secs, groove_path);

        // 3. Stage 2: Open-weight multi-track vocal and accompaniment synthesis (ACE-Step 1.5 / LeVo 2 / YuE2 / MiniMax3 / DiffRhythm2 / Muse / Stable Audio / MusicGen / MagentaRT2)
        let memory = SystemMemory::detect_live();
        let neural_model = memory.select_neural_model(&state.engine_mode);
        let chosen_model_id = state
            .selected_model
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("auto"))
            .map(|m| {
                music_fusion::hf_model_discovery::HfModelDiscoveryEngine::resolve_model_entry(m)
                    .map(|e| e.id)
                    .unwrap_or_else(|| m.to_string())
            })
            .unwrap_or_else(|| neural_model.model_id().to_string());
        log::info!(
            "Node 2: Neural model selection -> '{}' (hw_choice={:?}, engine_mode={})",
            chosen_model_id, neural_model, state.engine_mode
        );

        let mut synthesized_via_hf = false;
        let allow_neural = !state.is_pure_rust()
            && neural_model != music_fusion::memory::NeuralModelChoice::PureRustFallback;

        if allow_neural {
            let uv_bridge = crate::python_bridge::UvBridge::new();
            let maybe_python = uv_bridge.resolve_ml_python(&PathBuf::from(".venv"), "torch");

            if let Some(python_bin) = maybe_python {
                let version_dir = stems_dir.parent().unwrap_or(&stems_dir);
                let genre_file = version_dir.join("genre.txt");
                let lyrics_file = version_dir.join("lyrics.txt");
                if !genre_file.exists() {
                    let prompt = if !state.style_prompt.trim().is_empty() {
                        state.style_prompt.clone()
                    } else {
                        format!("{} track at {} BPM in {}", state.genre, state.bpm, state.key_signature)
                    };
                    let _ = fs::write(&genre_file, prompt);
                }
                if !lyrics_file.exists() {
                    let _ = fs::write(&lyrics_file, &state.lyrics);
                }

                let script_path =
                    music_fusion::hf_model_discovery::resolve_worker_script("workers/generate_song.py");
                let args = crate::python_bridge::GenerateSongArgs {
                    model_id: chosen_model_id.clone(),
                    genre_txt: genre_file,
                    lyrics_txt: lyrics_file,
                    output_dir: stems_dir.clone(),
                    max_duration_secs: self.max_duration_secs.or(Some(duration_secs)),
                    bpm: state.bpm,
                    key_signature: state.key_signature.clone(),
                    lora_adapter_path: state.lora_adapter_path.clone(),
                    commercial_only: state.commercial_only,
                    auto_download: true,
                    device: if memory.has_usable_gpu() && memory.gpu_vram_free_gb >= 1.5 {
                        "cuda".to_string()
                    } else {
                        "cpu".to_string()
                    },
                };
                match uv_bridge
                    .run_generate_song(&python_bin, &script_path, &args, self.subprocess_timeout_secs)
                    .await
                {
                    Ok(output) => {
                        // If neural engine is instrumental-only (e.g. MusicGen / Stable Audio) and lyrics exist,
                        // overlay key-calibrated neural AvaNeural/AndrewNeural singing onto yue_vocals.wav!
                        let is_instrumental = state.lyrics.to_ascii_lowercase().contains("pure instrumental")
                            || state
                                .blueprint
                                .as_ref()
                                .is_some_and(|bp| bp.stem_mix.resolve_channel("vocals").mute);
                        let vocals_need_overlay = !is_instrumental
                            && !state.lyrics.trim().is_empty()
                            && AudioBuffer::from_wav_file(&output.vocals_path)
                                .map(|b| b.peak_level() < 0.005)
                                .unwrap_or(false);
                        if vocals_need_overlay {
                            let inst_dur = AudioBuffer::from_wav_file(&output.instrumentals_path)
                                .map(|b| b.duration_secs())
                                .unwrap_or(duration_secs);
                            let key_root_hz = Self::parse_key_signature_root_hz(&state.key_signature);
                            let v_buf = Self::synthesize_melodic_singing_vocal_stem(
                                state,
                                &stems_dir,
                                inst_dur,
                                48_000,
                                state.bpm.clamp(40, 220) as f32,
                                key_root_hz,
                            );
                            let _ = v_buf.to_wav_file_with_format(&output.vocals_path, WavBitDepth::Pcm16);
                        }
                        state.set_stem(STEM_YUE_VOCALS, output.vocals_path);
                        state.set_stem(STEM_YUE_INSTRUMENTALS, output.instrumentals_path);
                        for (stem_key, stem_path) in output.extra_stems {
                            state.set_stem(&stem_key, stem_path);
                        }
                        synthesized_via_hf = true;
                        state.rendered_by_neural = true;
                        println!(
                            "🎛️  [SYNTHESIS ENGINE] Track rendered by Open-Weight Model '{}' ({} / VRAM: {:.2} GB free)",
                            chosen_model_id,
                            args.device,
                            memory.gpu_vram_free_gb
                        );
                    }
                    Err(e) => {
                        println!(
                            "⚠️  [SYNTHESIS ENGINE FALLBACK] Open-weight weights/dependencies unavailable ({}); falling back to pure-Rust physical modeling synthesizer.",
                            e
                        );
                    }
                }
            } else {
                println!(
                    "⚠️  [SYNTHESIS ENGINE FALLBACK] Python/uv runtime unavailable; falling back to pure-Rust physical modeling synthesizer."
                );
            }
        }

        // 4. Pure-Rust DSP fallback multi-stem harmonic renderer
        if !synthesized_via_hf {
            state.rendered_by_neural = false;
            println!(
                "🎹  [SYNTHESIS ENGINE] Track rendered by pure-Rust physical modeling synthesizer (genre: {}, {} BPM in {})",
                state.genre, state.bpm, state.key_signature
            );
            let (vocals_path, inst_path, discrete_paths) =
                self.render_pure_rust_dual_stems(state, &stems_dir, &groove_buf)?;
            state.set_stem(STEM_YUE_VOCALS, vocals_path);
            state.set_stem(STEM_YUE_INSTRUMENTALS, inst_path);
            for (k, p) in discrete_paths {
                state.set_stem(k, p);
            }
            log::info!("Node 2: Successfully generated genre-matched multi-stem buffers via pure-Rust DSP engine");
        }

        state.history.push(
            "Node 2 (Groove & YuE Synthesis) completed: draft_groove, yue_vocals, yue_instrumentals registered".to_string()
        );

        Ok(())
    }

    /// Stage 1: Synthesizes draft groove across canonical styles.
    fn generate_draft_groove(
        &self,
        state: &MusicProductionState,
        duration_secs: f32,
    ) -> Result<AudioBuffer, PipelineError> {
        let genre_name = if !state.genre.is_empty() {
            &state.genre
        } else {
            "Roots Reggae"
        };
        let bpm = state.bpm.clamp(40, 220);
        let buffer = UniversalDrumSynthesizer::generate_groove(genre_name, bpm, duration_secs);
        Ok(buffer)
    }

    /// Stage 2: Executes external YuE subprocess with deterministic process isolation & VRAM cleanup.
    #[allow(dead_code)]
    async fn execute_yue_subprocess(
        &self,
        _state: &MusicProductionState,
        stems_dir: &Path,
        groove_path: &Path,
    ) -> Result<(PathBuf, PathBuf), PipelineError> {
        let version_dir = stems_dir.parent().unwrap_or(stems_dir);
        let genre_file = version_dir.join("genre.txt");
        let lyrics_file = version_dir.join("lyrics.txt");

        let expected_vocals = stems_dir.join("yue_vocals.wav");
        let expected_inst = stems_dir.join("yue_instrumentals.wav");

        let python_bin = std::env::var("YUE_PYTHON_BIN").unwrap_or_else(|_| "python".to_string());
        let infer_script = std::env::var("YUE_INFER_SCRIPT").unwrap_or_else(|_| "infer.py".to_string());

        // Verify required input files exist
        if !genre_file.exists() || !lyrics_file.exists() {
            return Err(PipelineError::StateError(
                "Missing genre.txt or lyrics.txt required for YuE inference".to_string(),
            ));
        }

        let mut cmd = tokio::process::Command::new(&python_bin);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        cmd.arg(&infer_script)
            .arg("--stage1_model").arg("m-a-p/YuE-s1-7B-anneal-en-icl")
            .arg("--stage2_model").arg("m-a-p/YuE-s2-1B-general")
            .arg("--genre_txt").arg(&genre_file)
            .arg("--lyrics_txt").arg(&lyrics_file)
            .arg("--groove_audio").arg(groove_path)
            .arg("--output_dir").arg(stems_dir)
            .arg("--cuda_idx").arg("0");

        log::info!("Node 2: Spawning YuE subprocess: {:?}", cmd);

        // Spawn child process
        let child = cmd.spawn().map_err(|e| {
            PipelineError::SubprocessError {
                stage: "Stage2YuE".to_string(),
                message: format!("Failed to spawn {}: {}", python_bin, e),
            }
        })?;

        // Enforce execution timeout
        let timeout_duration = Duration::from_secs(self.subprocess_timeout_secs);
        let output_res = tokio::time::timeout(timeout_duration, child.wait_with_output()).await;

        let output = match output_res {
            Ok(res) => res.map_err(|e| PipelineError::SubprocessError {
                stage: "Stage2YuE".to_string(),
                message: format!("Subprocess I/O error: {}", e),
            })?,
            Err(_) => {
                return Err(PipelineError::SubprocessTimeout {
                    stage: "Stage2YuE".to_string(),
                    timeout_secs: self.subprocess_timeout_secs,
                });
            }
        };

        // Note: The child process handle has now terminated and dropped.
        // Windows WDDM / CUDA kernel driver automatically reclaims 100% of GPU memory!

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(PipelineError::SubprocessError {
                stage: "Stage2YuE".to_string(),
                message: format!("Subprocess exited with code {:?}: {}", output.status.code(), stderr),
            });
        }

        // Verify expected stem output files exist
        if !expected_vocals.exists() || !expected_inst.exists() {
            return Err(PipelineError::MissingStem(
                "YuE subprocess completed successfully but output stems were not found on disk".to_string(),
            ));
        }

        Ok((expected_vocals, expected_inst))
    }

    /// Pure-Rust DSP Multi-Stem Harmonic Renderer.
    /// Synthesizes genre-matched discrete instrument stems (`bass`, `guitar`, `keys_synths`,
    /// `ambience_fx`), combined `yue_instrumentals.wav`, and melodic `yue_vocals.wav`.
    fn render_pure_rust_dual_stems(
        &self,
        state: &MusicProductionState,
        stems_dir: &Path,
        groove_buf: &AudioBuffer,
    ) -> Result<(PathBuf, PathBuf, Vec<(&'static str, PathBuf)>), PipelineError> {
        let sample_rate = groove_buf.sample_rate;
        let frames = groove_buf.frame_count();
        let duration_secs = groove_buf.duration_secs();
        let bpm = state.bpm.clamp(40, 220) as f32;

        let key_root_hz = Self::parse_key_signature_root_hz(&state.key_signature);

        // 1. Synthesize genre-matched, key-locked discrete instrument stems
        let genre_stems = music_dsp::genre_instruments::render_genre_instrument_stems(
            &state.genre,
            &state.style_prompt,
            &state.key_signature,
            key_root_hz,
            bpm as u32,
            duration_secs,
            sample_rate,
        );

        let mut inst_buf = groove_buf.clone();
        for i in 0..frames {
            let l_drum = inst_buf.samples[i * 2];
            let r_drum = inst_buf.samples[i * 2 + 1];
            let l_bed = if i * 2 < genre_stems.combined_bed.samples.len() {
                genre_stems.combined_bed.samples[i * 2]
            } else {
                0.0
            };
            let r_bed = if i * 2 + 1 < genre_stems.combined_bed.samples.len() {
                genre_stems.combined_bed.samples[i * 2 + 1]
            } else {
                l_bed
            };

            inst_buf.samples[i * 2] = (l_drum * 0.44 + l_bed * 0.62).tanh() * 0.94;
            inst_buf.samples[i * 2 + 1] = (r_drum * 0.44 + r_bed * 0.62).tanh() * 0.94;
        }

        let inst_path = stems_dir.join("yue_instrumentals.wav");
        inst_buf.to_wav_file_with_format(&inst_path, WavBitDepth::Pcm16).map_err(|e| {
            PipelineError::DspError(format!("Failed to write yue_instrumentals.wav: {}", e))
        })?;

        // Persist discrete isolated instrument stems so the DAW mixer has genuine clean separation
        let p_bass = stems_dir.join("bass.wav");
        let p_guitar = stems_dir.join("guitar.wav");
        let p_keys = stems_dir.join("keys_synths.wav");
        let p_amb = stems_dir.join("ambience_fx.wav");
        genre_stems.bass.to_wav_file_with_format(&p_bass, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(format!("Failed to write bass.wav: {}", e)))?;
        genre_stems.guitar.to_wav_file_with_format(&p_guitar, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(format!("Failed to write guitar.wav: {}", e)))?;
        genre_stems.keys_synths.to_wav_file_with_format(&p_keys, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(format!("Failed to write keys_synths.wav: {}", e)))?;
        genre_stems.ambience_fx.to_wav_file_with_format(&p_amb, WavBitDepth::Pcm16)
            .map_err(|e| PipelineError::DspError(format!("Failed to write ambience_fx.wav: {}", e)))?;

        // 2. Synthesize Guide Vocal Stem (yue_vocals.wav) or silent track when instrumental-only
        let is_instrumental = state.lyrics.to_ascii_lowercase().contains("pure instrumental")
            || state
                .blueprint
                .as_ref()
                .is_some_and(|bp| bp.stem_mix.resolve_channel("vocals").mute);
        let vocal_buf = if is_instrumental {
            AudioBuffer::new(sample_rate, 2, duration_secs)
        } else {
            Self::synthesize_melodic_singing_vocal_stem(
                state,
                stems_dir,
                duration_secs,
                sample_rate,
                bpm,
                key_root_hz,
            )
        };

        let vocals_path = stems_dir.join("yue_vocals.wav");
        vocal_buf.to_wav_file_with_format(&vocals_path, WavBitDepth::Pcm16).map_err(|e| {
            PipelineError::DspError(format!("Failed to write yue_vocals.wav: {}", e))
        })?;

        Ok((
            vocals_path,
            inst_path,
            vec![
                (STEM_BASS, p_bass),
                (STEM_GUITAR, p_guitar),
                (STEM_KEYS_SYNTHS, p_keys),
                (STEM_AMBIENCE_FX, p_amb),
            ],
        ))
    }

    /// Synthesizes a true melodic singing vocal stem (`yue_vocals.wav`)
    /// locked strictly onto the musical scale (e.g. A Major Pentatonic at 76 BPM)
    /// with sustained sung vowels, 5.5 Hz vibrato, 3-part harmony choir backing,
    /// and warm studio reverb (never flat spoken desktop screen-reader TTS).
    fn synthesize_melodic_singing_vocal_stem(
        state: &MusicProductionState,
        _stems_dir: &Path,
        duration_secs: f32,
        sample_rate: u32,
        bpm: f32,
        key_root_hz: f32,
    ) -> AudioBuffer {
        let synth = music_dsp::melodic_singing::MelodicSingingSynthesizer::new(sample_rate);
        let lyrics = if !state.lyrics.trim().is_empty() {
            state.lyrics.as_str()
        } else if let Some(ref bp) = state.blueprint {
            bp.style_of_music.as_str()
        } else {
            "One love, one heart, let us get together and feel alright"
        };
        let is_minor = state.key_signature.to_ascii_lowercase().contains("minor")
            || state.key_signature.to_ascii_lowercase().contains("dorian")
            || state.key_signature.to_ascii_lowercase().contains("blues");
        let style_hint = format!("{} {}", state.genre, state.style_prompt);
        synth.synthesize_neural_song_vocal_track(
            duration_secs,
            bpm,
            key_root_hz,
            is_minor,
            lyrics,
            &style_hint,
        )
    }

    /// Helper to convert key signature name into fundamental root frequency in Hz.
    pub fn parse_key_signature_root_hz(key: &str) -> f32 {
        let upper = key.to_ascii_uppercase();
        if upper.starts_with("A#") || upper.starts_with("BB") {
            116.54 // Bb2 / A#2
        } else if upper.starts_with('A') {
            110.00 // A2
        } else if upper.starts_with('B') {
            123.47 // B2
        } else if upper.starts_with("C#") || upper.starts_with("DB") {
            138.59 // C#3 / Db3
        } else if upper.starts_with('C') {
            130.81 // C3
        } else if upper.starts_with("D#") || upper.starts_with("EB") {
            155.56 // Eb3 / D#3
        } else if upper.starts_with('D') {
            146.83 // D3
        } else if upper.starts_with('E') {
            164.81 // E3
        } else if upper.starts_with("F#") || upper.starts_with("GB") {
            185.00 // F#3 / Gb3
        } else if upper.starts_with('F') {
            174.61 // F3
        } else if upper.starts_with("G#") || upper.starts_with("AB") {
            207.65 // G#3 / Ab3
        } else if upper.starts_with('G') {
            196.00 // G3
        } else {
            110.00 // Default A
        }
    }
}

#[async_trait]
impl GraphNode for GrooveAndYueSynthesisNode {
    async fn execute(&self, state: &mut MusicProductionState) -> Result<(), PipelineError> {
        self.execute_node(state).await
    }

    fn name(&self) -> &str {
        "groove_and_yue_synthesis_node"
    }

    fn description(&self) -> &str {
        "Groove & YuE Synthesis: Draft groove, dual-stem vocals and instrumentals"
    }
}
