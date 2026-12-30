//! Node 3: Vocal Timbre Fusion Node (`vocal_timbre_fusion_node`).
//!
//! Responsibilities:
//! 1. Probes live hardware via `SystemMemory::detect_live()`.
//! 2. Consumes guide vocal stem (`yue_vocals.wav` or fallback).
//! 3. Stage 3: Vocal Timbre Conversion:
//!    - If GPU/HF mode: attempts out-of-process `Seed-VC` (`Plachtaa/Seed-VC`, `f0_condition=true`)
//!      with Windows `CREATE_NO_WINDOW` (0x08000000) and awaits process exit for 100% VRAM release.
//!    - If pure-Rust mode or fallback: executes pure-Rust formant & vocal fold rasp processor.
//! 4. Archetype matching across universal styles:
//!    - Jamaican Tenor (1977 Roots Reggae, F1=500, F2=1500, F3=2600 Hz, rasp=0.82)
//!    - Soulful R&B Soprano (Pop/Dance/Soul, F1=750, F2=1850, F3=2900 Hz, rasp=0.15)
//!    - Gritty Rock Baritone (Rock/Metal, F1=400, F2=1200, F3=2400 Hz, rasp=0.75)
//!    - Warm Acoustic Crooner (Jazz/Acoustic, F1=450, F2=1350, F3=2500 Hz, rasp=0.20)
//!    - Operatic Choral (Classical/Gospel, F1=600, F2=1600, F3=2800 Hz, rasp=0.05)
//!    - Rap Cadence (Hip-Hop/Trap, F1=550, F2=1450, F3=2550 Hz, rasp=0.40)
//! 5. Pitch-Lock Vocoder:
//!    - Invokes `PitchLockVocoder::align_and_pitch_lock` to snap fundamental pitch to key signature
//!      and preserve vocal phrasing alignment within <= 5 ms (<= 240 samples at 48 kHz) in pure-Rust mode.
//!    - When `state.rendered_by_neural == true`, preserves studio neural vocals untouched with safe headroom normalization.
//! 6. Headroom & Zero Digital Clipping:
//!    - Enforces soft ceiling clamp [-0.98, 0.98].
//! 7. Saves `raspy_tenor_vocals.wav` to `./storage/songs/<song_id>/v<version>/stems/raspy_tenor_vocals.wav`.
//! 8. Registers stem in `state.stem_paths` (`STEM_RASPY_TENOR_VOCALS`) and updates history.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use async_trait::async_trait;

use music_core::state::{
    MusicProductionState, STEM_DRAFT_GROOVE, STEM_RASPY_TENOR_VOCALS, STEM_YUE_VOCALS,
};
use music_dsp::vocal_formant::{
    apply_vocal_timbre, PitchLockVocoder, VocalArchetype,
};
use music_dsp::wav::{AudioBuffer, WavBitDepth};
use music_fusion::memory::{ExecutionRoute, PipelineStageKind, SystemMemory};

use crate::error::PipelineError;
use crate::graph::GraphNode;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Helper function to resolve the stems directory for a specific song version.
pub fn get_song_stems_dir(song_id: &str, version: u32) -> PathBuf {
    PathBuf::from(format!("storage/songs/{}/v{}/stems", song_id, version))
}

/// Node 3: Vocal Timbre Fusion Node.
#[derive(Debug, Clone, Default)]
pub struct VocalTimbreFusionNode {
    pub default_rasp_override: Option<f32>,
    pub subprocess_timeout_secs: u64,
    pub storage_dir: Option<PathBuf>,
}

impl VocalTimbreFusionNode {
    pub fn new() -> Self {
        Self {
            default_rasp_override: None,
            subprocess_timeout_secs: 300,
            storage_dir: None,
        }
    }

    pub fn with_rasp(mut self, rasp: f32) -> Self {
        self.default_rasp_override = Some(rasp.clamp(0.0, 1.0));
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

    /// Primary execution method for Node 3.
    pub async fn execute_node(&self, state: &mut MusicProductionState) -> Result<(), PipelineError> {
        state.record_node_transition("vocal_timbre_fusion_node");

        let stems_dir = self.resolve_stems_dir(&state.song_id, state.version);
        fs::create_dir_all(&stems_dir).map_err(PipelineError::IoError)?;

        let output_vocal_path = stems_dir.join("raspy_tenor_vocals.wav");

        // 1. Locate source guide vocal stem
        let source_vocal_path = if let Some(p) = state.get_stem(STEM_YUE_VOCALS) {
            p.clone()
        } else if let Some(p) = state.get_stem(STEM_DRAFT_GROOVE) {
            log::warn!("Node 3: yue_vocals not registered; using draft_groove as source bed");
            p.clone()
        } else {
            // Generate melodic singing fallback buffer if no stem exists
            let fallback_path = stems_dir.join("temp_guide_vocal.wav");
            let synth = music_dsp::melodic_singing::MelodicSingingSynthesizer::new(48000);
            let root_hz = crate::nodes::node2_groove_yue::GrooveAndYueSynthesisNode::parse_key_signature_root_hz(
                &state.key_signature,
            ) * 2.0;
            let lyrics = if !state.lyrics.trim().is_empty() { state.lyrics.as_str() } else { "Singing love and unity right through the night" };
            let buf = synth.synthesize_melodic_vocal_track(8.0, state.bpm as f32, root_hz, lyrics);
            buf.to_wav_file_with_format(&fallback_path, WavBitDepth::Pcm16).map_err(|e| {
                PipelineError::DspError(format!("Failed to write temp guide vocal: {}", e))
            })?;
            fallback_path
        };

        // 2. If neural model already synthesized vocals cleanly, preserve them untouched
        //    unless user explicitly dialed vocal sculpting parameters (pitch/formant/de-esser).
        if state.rendered_by_neural && state.get_stem(STEM_YUE_VOCALS).is_some() {
            let mut neural_buf = AudioBuffer::from_wav_file(&source_vocal_path).map_err(|e| {
                PipelineError::DspError(format!("Failed to load neural vocal stem {:?}: {}", source_vocal_path, e))
            })?;
            if let Some(ref bp) = state.blueprint {
                let vs = bp.stem_mix.vocal_sculpt.sanitized();
                if vs.pitch_shift_semitones.abs() > 0.05 || vs.formant_shift.abs() > 0.03 {
                    neural_buf = music_dsp::mixer_dsp::process_vocal_sculpt(&neural_buf, &vs);
                }
            }
            neural_buf.clamp(-0.96, 0.96);
            neural_buf.to_wav_file_with_format(&output_vocal_path, WavBitDepth::Pcm16).map_err(|e| {
                PipelineError::DspError(format!("Failed to write preserved neural vocal stem: {}", e))
            })?;
            state.set_stem(STEM_RASPY_TENOR_VOCALS, output_vocal_path.clone());
            state.history.push(format!(
                "Node 3 (Vocal Timbre Fusion) completed: preserved high-fidelity neural vocals -> '{}'",
                STEM_RASPY_TENOR_VOCALS
            ));
            return Ok(());
        }

        // 3. Hardware sizing decision for Stage 3 Voice Conversion (DSP path only; zero WAV sampling)
        let memory = SystemMemory::detect_live();
        let route = memory.route_stage(PipelineStageKind::Stage3VoiceConversion, &state.engine_mode);
        log::info!(
            "Node 3: Sizing decision for Stage3VoiceConversion -> {:?} (engine_mode: {})",
            route, state.engine_mode
        );

        let mut synthesized_via_hf = false;

        // 4. Optional external timbre subprocess (only when explicitly configured, without reference WAV sampling)
        if (route == ExecutionRoute::HuggingFaceGpu || route == ExecutionRoute::HuggingFaceCpu)
            && std::env::var_os("SEED_VC_SCRIPT").is_some()
        {
            match self.execute_seed_vc_subprocess(state, &source_vocal_path, &output_vocal_path).await {
                Ok(_) => {
                    synthesized_via_hf = true;
                    log::info!("Node 3: Successfully generated vocal timbre via subprocess");
                }
                Err(e) => {
                    log::warn!(
                        "Node 3: Vocal subprocess skipped/failed ({}); falling back to pure-Rust DSP vocal modeling",
                        e
                    );
                }
            }
        }

        // 5. Pure-Rust DSP Vocal Formant, Rasp & Pitch-Lock Processor
        if !synthesized_via_hf {
            self.render_pure_rust_vocal_timbre(state, &source_vocal_path, &output_vocal_path)?;
            log::info!("Node 3: Successfully generated vocal timbre via pure-Rust DSP engine");
        }

        // 5. Register output stem in state
        state.set_stem(STEM_RASPY_TENOR_VOCALS, output_vocal_path.clone());
        state.history.push(format!(
            "Node 3 (Vocal Timbre Fusion) completed: registered '{}'",
            STEM_RASPY_TENOR_VOCALS
        ));

        Ok(())
    }

    /// External vocal timbre subprocess execution (zero reference WAV sampling args).
    async fn execute_seed_vc_subprocess(
        &self,
        _state: &MusicProductionState,
        source_vocal_path: &Path,
        output_vocal_path: &Path,
    ) -> Result<(), PipelineError> {
        let python_bin = std::env::var("SEED_VC_PYTHON_BIN").unwrap_or_else(|_| "python".to_string());
        let script = std::env::var("SEED_VC_SCRIPT").unwrap_or_else(|_| "seed_vc_infer.py".to_string());

        let mut cmd = tokio::process::Command::new(&python_bin);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        cmd.arg(&script)
            .arg("--source").arg(source_vocal_path)
            .arg("--output").arg(output_vocal_path)
            .arg("--f0_condition").arg("true");

        log::info!("Node 3: Spawning vocal timbre subprocess: {:?}", cmd);

        let child = cmd.spawn().map_err(|e| PipelineError::SubprocessError {
            stage: "Stage3VoiceConversion".to_string(),
            message: format!("Failed to spawn {}: {}", python_bin, e),
        })?;

        let timeout_duration = Duration::from_secs(self.subprocess_timeout_secs);
        let output_res = tokio::time::timeout(timeout_duration, child.wait_with_output()).await;

        let output = match output_res {
            Ok(res) => res.map_err(|e| PipelineError::SubprocessError {
                stage: "Stage3VoiceConversion".to_string(),
                message: format!("Seed-VC subprocess I/O error: {}", e),
            })?,
            Err(_) => {
                return Err(PipelineError::SubprocessTimeout {
                    stage: "Stage3VoiceConversion".to_string(),
                    timeout_secs: self.subprocess_timeout_secs,
                });
            }
        };

        // Note: Child process handle dropped. 100% VRAM freed immediately!

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(PipelineError::SubprocessError {
                stage: "Stage3VoiceConversion".to_string(),
                message: format!("Seed-VC exited with code {:?}: {}", output.status.code(), stderr),
            });
        }

        if !output_vocal_path.exists() {
            return Err(PipelineError::MissingStem(
                "Seed-VC completed but output WAV file was not created on disk".to_string(),
            ));
        }

        Ok(())
    }

    /// Pure-Rust DSP Vocal Formant & Rasp Processor with Pitch-Lock Vocoder.
    fn render_pure_rust_vocal_timbre(
        &self,
        state: &MusicProductionState,
        source_vocal_path: &Path,
        output_vocal_path: &Path,
    ) -> Result<(), PipelineError> {
        // 1. Read input audio buffer
        let mut input_buf = AudioBuffer::from_wav_file(source_vocal_path).map_err(|e| {
            PipelineError::DspError(format!("Failed to load source vocal WAV {:?}: {}", source_vocal_path, e))
        })?;

        // If instrumental-only track, emit clean silent vocal stem instead of fabricating lyrics
        let is_instrumental = state.lyrics.to_ascii_lowercase().contains("pure instrumental")
            || state
                .blueprint
                .as_ref()
                .is_some_and(|bp| bp.stem_mix.resolve_channel("vocals").mute);
        if is_instrumental {
            let silent = AudioBuffer::new(input_buf.sample_rate.max(48_000), 2, input_buf.duration_secs().max(2.0));
            silent.to_wav_file_with_format(output_vocal_path, WavBitDepth::Pcm16).map_err(|e| {
                PipelineError::DspError(format!("Failed to write silent instrumental vocal stem: {}", e))
            })?;
            return Ok(());
        }

        // If guide vocal is silent or missing samples, synthesize melodic singing
        let max_input_peak = input_buf.samples.iter().fold(0.0f32, |acc, &s| acc.max(s.abs()));
        if max_input_peak < 0.005 {
            let synth = music_dsp::melodic_singing::MelodicSingingSynthesizer::new(input_buf.sample_rate);
            let root_hz = crate::nodes::node2_groove_yue::GrooveAndYueSynthesisNode::parse_key_signature_root_hz(
                &state.key_signature,
            ) * 2.0;
            let lyrics = if !state.lyrics.trim().is_empty() { state.lyrics.as_str() } else { "Singing love and freedom everywhere across the land" };
            let dur = input_buf.duration_secs().max(4.0);
            input_buf = synth.synthesize_melodic_vocal_track(dur, state.bpm as f32, root_hz, lyrics);
        }

        // 2. Select universal vocal archetype based on explicit VocalSculptConfig override or genre
        let vocal_sculpt = state
            .blueprint
            .as_ref()
            .map(|b| b.stem_mix.vocal_sculpt.sanitized())
            .unwrap_or_default();
        let archetype = music_dsp::mixer_dsp::parse_vocal_archetype_override(
            vocal_sculpt.archetype_override.as_deref(),
        )
        .unwrap_or_else(|| Self::select_vocal_archetype(&state.genre, state));
        let params = archetype.formant_parameters();

        // 3. Determine rasp amount
        let rasp = if let Some(custom) = self.default_rasp_override {
            custom
        } else if let Some(ref bp) = state.blueprint {
            bp.stem_mix.vocal_sculpt.rasp_intensity.max(bp.stem_mix.vocal_rasp_intensity * 0.5)
        } else {
            params.default_rasp
        };

        // 4. Keep clean silky pop/synthpop/r&b/ballad/choral vocals free of robotic rasp fuzz;
        //    apply subtle character rasp only for genres or explicit user requests that call for grit.
        let wants_clean_vocal = matches!(
            archetype,
            VocalArchetype::SoulfulRnbSoprano
                | VocalArchetype::WarmAcousticCrooner
                | VocalArchetype::OperaticChoral
        ) && self.default_rasp_override.is_none()
            && !state.style_prompt.to_ascii_lowercase().contains("rasp")
            && !state.style_prompt.to_ascii_lowercase().contains("grit");

        let mut final_buf = if wants_clean_vocal {
            input_buf.clone()
        } else {
            let effective_rasp = (rasp * 0.16).clamp(0.02, 0.14);
            let formant_and_rasp_buf = apply_vocal_timbre(&input_buf, effective_rasp, vocal_sculpt.pitch_shift_semitones);

            // 5. Apply Pitch-Lock Vocoder & transient phase alignment (<= 5 ms alignment error)
            let key_root_hz = crate::nodes::node2_groove_yue::GrooveAndYueSynthesisNode::parse_key_signature_root_hz(
                &state.key_signature,
            ) * 2.0; // Tenor octave
            let pitch_locked = PitchLockVocoder::align_and_pitch_lock(&formant_and_rasp_buf, state.bpm, key_root_hz);

            // 5b. Blend 90% pure dry articulated vocal + 10% warm studio tube character (zero comb-filter Haas ringing)
            let mut blended = input_buf.clone();
            let total_frames = blended.frame_count().min(pitch_locked.frame_count());
            let ch = blended.channels as usize;

            for f in 0..total_frames {
                for c in 0..ch {
                    let idx = f * ch + c;
                    let dry = input_buf.samples[idx];
                    let wet = pitch_locked.samples[idx];
                    blended.samples[idx] = (dry * 0.90 + wet * 0.10).clamp(-0.96, 0.96);
                }
            }
            blended
        };

        // 5c. Apply user vocal sculpting controls (pitch shift, formant shift, de-esser) when dialed
        if vocal_sculpt.pitch_shift_semitones.abs() > 0.05 || vocal_sculpt.formant_shift.abs() > 0.03 {
            final_buf = music_dsp::mixer_dsp::process_vocal_sculpt(&final_buf, &vocal_sculpt);
        }

        // Normalize vocal stem to 0.90 peak so vocals are always loud, upfront, and unmistakable
        let mut max_vocal_peak = 0.0f32;
        for &s in &final_buf.samples {
            let a = s.abs();
            if a > max_vocal_peak {
                max_vocal_peak = a;
            }
        }
        if max_vocal_peak > 0.01 {
            let norm_scale = (0.90 / max_vocal_peak).clamp(0.5, 4.0);
            for s in &mut final_buf.samples {
                *s = (*s * norm_scale).clamp(-0.96, 0.96);
            }
        }

        // 6. Verify zero clipping and enforce safe broadcast headroom [-0.98, 0.98]
        final_buf.clamp(-0.98, 0.98);

        // 8. Write to disk
        final_buf.to_wav_file_with_format(output_vocal_path, WavBitDepth::Pcm16).map_err(|e| {
            PipelineError::DspError(format!("Failed to write raspy_tenor_vocals.wav: {}", e))
        })?;

        Ok(())
    }

    /// Selects universal vocal archetype based on genre name and blueprint hints.
    pub fn select_vocal_archetype(genre: &str, state: &MusicProductionState) -> VocalArchetype {
        let g = genre.to_ascii_lowercase();

        // 1. Check if state style prompt or blueprint explicitly asks for raspy Jamaican tenor
        if g.contains("reggae") || g.contains("dub") || g.contains("roots")
            || state.style_prompt.to_ascii_lowercase().contains("jamaican")
            || state.style_prompt.to_ascii_lowercase().contains("marley")
        {
            return VocalArchetype::JamaicanTenor;
        }

        // 2. Check other universal genres
        if g.contains("pop") || g.contains("r&b") || g.contains("rnb") || g.contains("soul") || g.contains("dance") {
            VocalArchetype::SoulfulRnbSoprano
        } else if g.contains("rock") || g.contains("metal") || g.contains("punk") || g.contains("grunge") {
            VocalArchetype::GrittyRockBaritone
        } else if g.contains("jazz") || g.contains("crooner") || g.contains("acoustic") || g.contains("blues") || g.contains("folk") {
            VocalArchetype::WarmAcousticCrooner
        } else if g.contains("classical") || g.contains("opera") || g.contains("choral") || g.contains("gospel") {
            VocalArchetype::OperaticChoral
        } else if g.contains("hip-hop") || g.contains("hiphop") || g.contains("trap") || g.contains("rap") || g.contains("boom-bap") {
            VocalArchetype::RapCadence
        } else {
            VocalArchetype::JamaicanTenor // Default canonical flagship preset
        }
    }
}

#[async_trait]
impl GraphNode for VocalTimbreFusionNode {
    async fn execute(&self, state: &mut MusicProductionState) -> Result<(), PipelineError> {
        self.execute_node(state).await
    }

    fn name(&self) -> &str {
        "vocal_timbre_fusion_node"
    }

    fn description(&self) -> &str {
        "Vocal Timbre Fusion: Formant shaping, vocal fold rasp, and pitch-lock vocoder"
    }
}
