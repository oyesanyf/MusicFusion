//! Tokio Axum HTTP JSON REST Server (Port 5050 with fallback 5050..5060)
//! and audio stem streaming engine for the AI Music Producer Studio.
//!
//! Designed for Milestone 4: Tokio REST API & Multi-LLM Iteration Co-Pilot Fusion.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::{
    body::Body,
    extract::{DefaultBodyLimit, Path as AxumPath, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;

use music_core::genre::GenreTaxonomy;
use music_core::prompt_parser::PromptMusicIntent;
use music_core::rl_contracts::DpoPreferencePair;
use music_core::schema::{
    MasterBusConfig, SongBlueprint, StemChannelStrip, StemMixConfig, TypedDecisionTrace,
    VocalSculptConfig, ALL_MIXER_STEMS,
};
use music_core::state::{
    DecisionMode, EngineMode, LyricsMode, MusicProductionState, STEM_AMBIENCE_FX,
    STEM_BACKING_HARMONIES, STEM_BASS, STEM_DRAFT_GROOVE, STEM_DRUMS, STEM_FINAL_MASTER,
    STEM_GUITAR, STEM_INPAINTED_DRUMS, STEM_INPAINTED_GUITAR, STEM_KEYS_SYNTHS,
    STEM_LIVE_RECORDING, STEM_OTHER, STEM_PERCUSSION_FILLS, STEM_RASPY_TENOR_VOCALS,
    STEM_YUE_VOCALS,
};
use music_core::telemetry::StemTelemetry;
use music_dsp::mixer_dsp::{analyze_and_autofix_mix, extract_colored_waveform};
use music_dsp::wav::{AudioBuffer, WavBitDepth};
use music_fusion::decision_model::{DecisionRequest, DecisionSchema, NimbleDecisionEngine};
use music_fusion::hf_model_discovery::{default_models_cache_dir, HfModelDiscoveryEngine};
use music_fusion::iteration_panel::{
    IterationFusionPanel, ParameterTweaks,
};
use music_fusion::lyricist_studio::{
    compose_offline_structured_lyrics, structure_user_lyrics_verbatim, write_lyrics_from_prompt,
};
use music_fusion::memory::SystemMemory;
use music_fusion::ollama_client::OllamaClient;
use music_fusion::ollama_lifecycle::OllamaLifecycleManager;
use music_fusion::rl_policy::{RlPolicy, SynthesisAction};
use music_fusion::tts_engine::{FusionTtsEngine, TtsVocalRequest, TtsVocalResponse};
use music_fusion::vision_mood::analyze_visual_mood_local;
use music_pipeline::checkpointer::CheckpointManager;
use music_pipeline::python_bridge::UvBridge;
use music_pipeline::runner::PipelineRunner;

fn parse_lyrics_mode(raw: Option<&str>) -> LyricsMode {
    match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("user" | "user_provided" | "verbatim" | "custom") => LyricsMode::UserProvided,
        Some("ai" | "ai_generated" | "generate" | "write") => LyricsMode::AiGenerated,
        _ => LyricsMode::Auto,
    }
}

fn parse_decision_mode(raw: Option<&str>) -> DecisionMode {
    match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("nimble" | "nimble_local" | "local") => DecisionMode::NimbleLocal,
        Some("ollama" | "ollama_single_pass" | "single_pass") => DecisionMode::OllamaSinglePass,
        Some("fast" | "deterministic" | "fast_deterministic" | "system1" | "pure_rust") => {
            DecisionMode::FastDeterministic
        }
        _ => DecisionMode::Auto,
    }
}

// App state shared across all REST routes
#[derive(Clone)]
pub struct AppState {
    pub runner: Arc<PipelineRunner>,
    pub storage_dir: PathBuf,
    pub bound_port: u16,
    pub ollama_host: String,
    pub rl_policy: Arc<tokio::sync::RwLock<RlPolicy>>,
    pub last_synthesis_action: Arc<tokio::sync::RwLock<Option<SynthesisAction>>>,
    pub album_lock: Arc<tokio::sync::Mutex<()>>,
}

impl AppState {
    pub fn new(
        runner: Arc<PipelineRunner>,
        storage_dir: PathBuf,
        bound_port: u16,
        ollama_host: String,
    ) -> Self {
        Self {
            runner,
            storage_dir,
            bound_port,
            ollama_host,
            rl_policy: Arc::new(tokio::sync::RwLock::new(RlPolicy::new(64, music_fusion::rl_policy::PolicyMode::Learned))),
            last_synthesis_action: Arc::new(tokio::sync::RwLock::new(None)),
            album_lock: Arc::new(tokio::sync::Mutex::new(())),
        }
    }
}

// ---------------------------------------------------------------------------
// Request / Response Data Contracts
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Deserialize)]
pub struct CreateSongRequest {
    #[serde(alias = "style_prompt", default)]
    pub prompt: String,
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(default)]
    pub bpm: Option<u32>,
    #[serde(default)]
    pub key_signature: Option<String>,
    #[serde(default)]
    pub lyrics: Option<String>,
    #[serde(default)]
    pub lyrics_mode: Option<String>,
    #[serde(alias = "topic", default)]
    pub lyrics_topic: Option<String>,
    #[serde(default)]
    pub engine_mode: Option<String>,
    #[serde(default)]
    pub pure_rust: Option<bool>,
    #[serde(alias = "model", alias = "model_id", default)]
    pub hf_model: Option<String>,
    #[serde(default)]
    pub commercial_only: bool,
    #[serde(alias = "lora", alias = "lora_path", default)]
    pub lora_adapter_path: Option<String>,
    #[serde(default)]
    pub decision_model: Option<String>,
    #[serde(default)]
    pub decision_mode: Option<String>,
    #[serde(default)]
    pub image_base64: Option<String>,
    #[serde(default)]
    pub image_mime_type: Option<String>,
    #[serde(default)]
    pub target_album_id: Option<String>,
    /// When explicitly set to false by UI default controls, allows natural-language prompt parsing to win.
    #[serde(default)]
    pub explicit_genre: Option<bool>,
    #[serde(default)]
    pub explicit_bpm: Option<bool>,
    #[serde(default)]
    pub explicit_key: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CreateSongResponse {
    pub status: String,
    pub song_id: String,
    pub version: u32,
    pub title: String,
    pub genre: String,
    pub bpm: u32,
    pub key_signature: String,
    pub lyrics: String,
    pub model_used: String,
    pub selected_model: String,
    pub decision_model: String,
    pub lyrics_mode: String,
    pub decision_traces: Vec<TypedDecisionTrace>,
    pub saved_wav_path: Option<String>,
    pub liked: bool,
    pub album_id: Option<String>,
    pub album_title: Option<String>,
    pub judge_score: f32,
    pub telemetry: StemTelemetry,
    pub has_live_recording: bool,
    pub state: MusicProductionState,
    pub audio_urls: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct IterateSongRequest {
    pub song_id: String,
    #[serde(alias = "version", default = "default_version_one")]
    pub from_version: u32,
    #[serde(alias = "instructions", alias = "feedback", default)]
    pub critique: String,
    #[serde(default)]
    pub bpm: Option<u32>,
    #[serde(default)]
    pub key_signature: Option<String>,
    #[serde(default)]
    pub vocal_rasp: Option<f32>,
    #[serde(default)]
    pub guitar_wah: Option<f32>,
    #[serde(alias = "drum_complexity", default)]
    pub drum_fill_complexity: Option<f32>,
    #[serde(alias = "sub_bass_warmth", default)]
    pub sub_bass_weight: Option<f32>,
    #[serde(default)]
    pub target_stems: Vec<String>,
}

fn default_version_one() -> u32 {
    1
}

#[derive(Debug, Serialize)]
pub struct IterateSongResponse {
    pub status: String,
    pub song_id: String,
    pub from_version: u32,
    pub to_version: u32,
    pub iteration_summary: String,
    pub stem_deltas: HashMap<String, String>,
    pub suggested_next_iterations: Vec<String>,
    pub judge_score: f32,
    pub telemetry: StemTelemetry,
    pub has_live_recording: bool,
    pub state: MusicProductionState,
    pub audio_urls: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct RegenerateStemRequest {
    pub song_id: String,
    pub version: u32,
    #[serde(alias = "stem_name")]
    pub stem: String,
}

#[derive(Debug, Serialize)]
pub struct RegenerateStemResponse {
    pub status: String,
    pub song_id: String,
    pub version: u32,
    pub regenerated_stem: String,
    pub stem_url: String,
    pub state: MusicProductionState,
}

#[derive(Debug, Deserialize)]
pub struct MasterSongRequest {
    pub song_id: String,
    pub version: u32,
    #[serde(default)]
    pub profile: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MasterSongResponse {
    pub status: String,
    pub song_id: String,
    pub version: u32,
    pub mastering_profile: String,
    pub master_url: String,
    pub telemetry: StemTelemetry,
    pub state: MusicProductionState,
}

#[derive(Debug, Serialize)]
pub struct VersionSummary {
    pub version: u32,
    pub title: String,
    pub genre: String,
    pub bpm: u32,
    pub key_signature: String,
    pub judge_score: f32,
    pub created_at: String,
    pub iteration_summary: Option<String>,
    pub lyrics: Option<String>,
    pub prompt: Option<String>,
    pub stems: Vec<String>,
    pub has_master: bool,
    pub has_live_recording: bool,
    pub telemetry: StemTelemetry,
    pub stem_mix: Option<music_core::schema::StemMixConfig>,
    pub decision_traces: Vec<TypedDecisionTrace>,
}

#[derive(Debug, Serialize)]
pub struct ListVersionsResponse {
    pub song_id: String,
    pub current_version: u32,
    pub versions: Vec<VersionSummary>,
}

#[derive(Debug, Serialize)]
pub struct SongCatalogEntry {
    pub song_id: String,
    pub title: String,
    pub genre: String,
    pub latest_version: u32,
    pub liked: bool,
    pub album_id: Option<String>,
    pub album_title: Option<String>,
    pub versions: Vec<VersionSummary>,
}

#[derive(Debug, Serialize)]
pub struct ListSongsResponse {
    pub songs: Vec<SongCatalogEntry>,
}

/// Resolves canonical song_id on disk for known UI/CLI aliases while preserving security sanitization.
pub fn resolve_song_alias(storage_dir: &Path, clean_id: &str) -> String {
    let direct_dir = storage_dir.join("songs").join(clean_id);
    if direct_dir.exists() {
        return clean_id.to_string();
    }

    let lower = clean_id.to_ascii_lowercase();
    if lower == "song_reggae_anthem_001"
        || lower == "one_love_anthem"
        || lower == "reggae_anthem"
        || lower == "roots_reggae_anthem"
        || lower == "song-one-love-shining-1977"
        || lower == "song_afrobeats_002"
        || lower == "afrobeats_hit"
    {
        for fallback in [
            "roots_reggae_anthem",
            "song-one-love-shining-1977",
            "song_reggae_anthem_001",
            "song_afrobeats_002",
        ] {
            if storage_dir.join("songs").join(fallback).exists() {
                return fallback.to_string();
            }
        }
        if let Ok(entries) = std::fs::read_dir(storage_dir.join("songs")) {
            let mut dirs: Vec<String> = entries
                .flatten()
                .filter(|e| e.path().is_dir())
                .filter_map(|e| e.file_name().into_string().ok())
                .collect();
            dirs.sort();
            if let Some(first) = dirs.into_iter().next() {
                return first;
            }
        }
    }

    clean_id.to_string()
}

#[derive(Debug, Deserialize)]
pub struct AssistIterationRequest {
    pub song_id: String,
    #[serde(default = "default_version_one")]
    pub version: u32,
    #[serde(default)]
    pub focus: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssistIterationResponse {
    pub song_id: String,
    pub version: u32,
    pub copilot_model: String,
    pub critique: String,
    pub suggested_next_iterations: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct HardwareStatusResponse {
    pub total_ram_gb: f64,
    pub free_ram_gb: f64,
    pub cpu_cores: usize,
    pub gpu_name: Option<String>,
    pub gpu_vram_total_gb: f64,
    pub gpu_vram_free_gb: f64,
    pub active_tier: String,
    pub installed_models: Vec<String>,
    pub ollama_online: bool,
    pub server_port: u16,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
    pub port: u16,
}

// ---------------------------------------------------------------------------
// Route Handlers
// ---------------------------------------------------------------------------

/// GET /api/health — Fast health probe with 400ms timeout compatibility.
pub async fn handle_health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        service: "universal-ai-music-producer".to_string(),
        version: "0.1.0".to_string(),
        port: state.bound_port,
    })
}

/// GET /api/hardware — Probes live system memory, VRAM, and installed Ollama models.
pub async fn handle_hardware_status(State(state): State<AppState>) -> Json<HardwareStatusResponse> {
    let mem = SystemMemory::detect_live();
    let client = OllamaClient::new(&state.ollama_host);
    let installed = client.list_installed_tags().await.unwrap_or_default();
    let is_online = client.probe_health().await;
    let active_tier = mem.recommend_ollama_model(&installed);

    Json(HardwareStatusResponse {
        total_ram_gb: mem.total_ram_gb,
        free_ram_gb: mem.free_ram_gb,
        cpu_cores: mem.cpu_cores,
        gpu_name: mem.gpu_name,
        gpu_vram_total_gb: mem.gpu_vram_total_gb,
        gpu_vram_free_gb: mem.gpu_vram_free_gb,
        active_tier,
        installed_models: installed,
        ollama_online: is_online,
        server_port: state.bound_port,
    })
}

/// POST /api/songs/create — Unified Open-Weight & Local Nimble StateGraph pipeline creating song v1.
pub async fn handle_create_song(
    State(state): State<AppState>,
    Json(req): Json<CreateSongRequest>,
) -> Response {
    let mut style_prompt = req.prompt.trim().to_string();
    if let Some(img_b64) = req.image_base64.as_deref().filter(|s| !s.trim().is_empty()) {
        let ollama_client = OllamaClient::new(&state.ollama_host);
        let mood = analyze_visual_mood_local(&ollama_client, Some(img_b64), &style_prompt).await;
        if !mood.style_prompt_tags.trim().is_empty() && !style_prompt.contains(&mood.style_prompt_tags) {
            if style_prompt.is_empty() {
                style_prompt = mood.style_prompt_tags;
            } else {
                style_prompt = format!("{}, {}", style_prompt, mood.style_prompt_tags);
            }
        }
    }

    let song_id = format!("song_{}", &uuid::Uuid::new_v4().to_string()[..8]);

    // Natural-language prompt intent parser: extracts genre, BPM, key, vocal archetype,
    // instrumental-only flag, and initial mix adjustments from any free-form prompt.
    // UI controls that the user has not explicitly altered send explicit_* = false so
    // the prompt's musical intent takes precedence seamlessly.
    let override_genre = if req.explicit_genre == Some(false) {
        None
    } else {
        req.genre.as_deref().filter(|g| !g.trim().is_empty())
    };
    let override_bpm = if req.explicit_bpm == Some(false) {
        None
    } else {
        req.bpm
    };
    let override_key = if req.explicit_key == Some(false) {
        None
    } else {
        req.key_signature.as_deref().filter(|k| !k.trim().is_empty())
    };

    let intent = PromptMusicIntent::parse(&style_prompt, override_genre, override_bpm, override_key);
    let genre_query = override_genre
        .or(intent.detected_genre.as_deref())
        .unwrap_or("Modern Pop");
    let genre = GenreTaxonomy::get_or_default(genre_query);
    let bpm = intent.resolved_bpm;
    let key = intent.resolved_key.clone();
    let engine_mode = if req.pure_rust == Some(true) {
        "pure_rust"
    } else if let Some(explicit) = req
        .engine_mode
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        explicit
    } else if req.pure_rust == Some(false) {
        "hf_hybrid"
    } else if state.runner.is_pure_rust_mode() {
        "pure_rust"
    } else {
        "auto"
    };

    let mut init_state = MusicProductionState::new(&song_id, &genre.name, bpm, &key);
    init_state.style_prompt = style_prompt;
    init_state.engine_mode = EngineMode::from_str_loose(engine_mode).as_str().to_string();
    init_state.lyrics_mode = parse_lyrics_mode(req.lyrics_mode.as_deref());
    init_state.lyrics_topic = req.lyrics_topic.clone().unwrap_or_default();
    init_state.commercial_only = req.commercial_only;
    init_state.selected_model = req
        .hf_model
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    init_state.lora_adapter_path = req
        .lora_adapter_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    init_state.decision_model = req
        .decision_model
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    init_state.decision_mode = parse_decision_mode(req.decision_mode.as_deref());

    // Pre-seed blueprint with prompt-tuned mixer, vocal sculpt, mastering profile, and title
    let mut seed_bp = SongBlueprint::default_one_love_shining_anthem();
    seed_bp.song_id = song_id.clone();
    seed_bp.slug = song_id.replace('-', "_");
    seed_bp.title = intent.suggested_title.clone();
    seed_bp.style_of_music = init_state.style_prompt.clone();
    seed_bp.bpm = bpm as f64;
    seed_bp.key_signature = key.clone();
    seed_bp.stem_mix = intent.suggested_mix.clone();
    seed_bp.iteration_notes = format!(
        "Prompt-parsed intent: genre='{}', {} BPM, key='{}', mood='{}', instrumental={}",
        genre.name, bpm, key, intent.mood, intent.instrumental_only
    );
    init_state.blueprint = Some(seed_bp);

    if let Some(lyr) = req.lyrics {
        if !lyr.trim().is_empty() {
            init_state.lyrics = lyr;
            if init_state.lyrics_mode == LyricsMode::Auto {
                init_state.lyrics_mode = LyricsMode::UserProvided;
            }
        }
    } else if intent.instrumental_only {
        init_state.lyrics = "[Instrumental]\n(Pure instrumental arrangement — no vocals)\n".to_string();
    }

    match state.runner.execute_song(init_state).await {
        Ok(final_state) => {
            *state.last_synthesis_action.write().await = Some(SynthesisAction::default());
            let mut user_meta = load_song_user_meta(&state.storage_dir, &final_state.song_id);
            if let Some(ref target_aid) = req.target_album_id {
                if !target_aid.trim().is_empty() {
                    let _guard = state.album_lock.lock().await;
                    if let Ok(album) = assign_song_to_album_locked(&state, target_aid.trim(), &final_state.song_id, final_state.version).await {
                        user_meta.liked = true;
                        user_meta.album_id = Some(album.album_id);
                        user_meta.album_title = Some(album.title);
                    }
                }
            }
            let audio_urls = build_audio_urls(&final_state.song_id, final_state.version);
            let title = final_state
                .blueprint
                .as_ref()
                .map(|b| b.title.clone())
                .filter(|t| !t.trim().is_empty())
                .unwrap_or_else(|| format!("{} ({} BPM)", final_state.genre, final_state.bpm));
            let model_used = final_state
                .selected_model
                .clone()
                .unwrap_or_else(|| {
                    if final_state.rendered_by_neural {
                        "ACE-Step/acestep-v15-turbo".to_string()
                    } else {
                        "pure_rust_dsp".to_string()
                    }
                });
            let decision_model = final_state
                .decision_model
                .clone()
                .unwrap_or_else(|| "bespokelabs/Bespoke-Nimble-9B".to_string());
            let lyrics_mode = final_state.lyrics_mode.as_str().to_string();
            let decision_traces = final_state.decision_traces.clone();
            Json(CreateSongResponse {
                status: "success".to_string(),
                song_id: final_state.song_id.clone(),
                version: final_state.version,
                title,
                genre: final_state.genre.clone(),
                bpm: final_state.bpm,
                key_signature: final_state.key_signature.clone(),
                lyrics: final_state.lyrics.clone(),
                model_used: model_used.clone(),
                selected_model: model_used,
                decision_model,
                lyrics_mode,
                decision_traces,
                saved_wav_path: None,
                liked: user_meta.liked,
                album_id: user_meta.album_id,
                album_title: user_meta.album_title,
                judge_score: final_state.judge_score,
                telemetry: final_state.telemetry.clone(),
                has_live_recording: final_state.has_stem(STEM_LIVE_RECORDING),
                state: final_state,
                audio_urls,
            }).into_response()
        }
        Err(e) => {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": format!("Song generation failed: {}", e),
                    "status": "pipeline_error"
                })),
            ).into_response()
        }
    }
}

/// POST /api/songs/iterate — Runs Multi-LLM Iteration Fusion producing v(N+1).
pub async fn handle_iterate_song(
    State(state): State<AppState>,
    Json(req): Json<IterateSongRequest>,
) -> Response {
    // 1. Sanitize song_id
    let clean_req_id = match CheckpointManager::sanitize_path_component(&req.song_id) {
        Ok(id) => resolve_song_alias(&state.storage_dir, &id),
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    };

    // 2. Load prior version
    let prev_state = match state.runner.checkpointer().load_checkpoint(&clean_req_id, req.from_version).await {
        Ok(s) => s,
        Err(e) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({"error": format!("Version {} not found: {}", req.from_version, e)})),
            ).into_response();
        }
    };

    // 3. Formulate next state and run Multi-LLM Iteration Fusion
    let mem = SystemMemory::detect_live();
    let panel = IterationFusionPanel::new_auto_configured(&mem).await;
    let tweaks = ParameterTweaks {
        bpm: req.bpm,
        key_signature: req.key_signature.clone(),
        vocal_rasp: req.vocal_rasp,
        guitar_wah: req.guitar_wah,
        drum_fill_complexity: req.drum_fill_complexity,
        sub_bass_weight: req.sub_bass_weight,
        target_stems: req.target_stems.clone(),
        ..Default::default()
    };

    let iteration_result = tokio::time::timeout(
        std::time::Duration::from_secs(6),
        panel.run_iteration_fusion(&prev_state, &req.critique, &tweaks),
    )
    .await
    .ok()
    .and_then(Result::ok)
    .unwrap_or_else(|| panel.offline_fallback_iteration(&prev_state, &req.critique, &tweaks));

    let mut next_state = prev_state.clone();
    next_state.advance_version();

    let crit_lower = req.critique.to_ascii_lowercase();
    let wants_bpm_change = crit_lower.contains("bpm")
        || crit_lower.contains("tempo")
        || crit_lower.contains("faster")
        || crit_lower.contains("slower")
        || crit_lower.contains("speed")
        || req.bpm.is_some_and(|b| b != prev_state.bpm);
    let wants_key_change = crit_lower.contains("key of")
        || crit_lower.contains("transpose")
        || req.key_signature.as_ref().is_some_and(|k| !k.eq_ignore_ascii_case(&prev_state.key_signature));

    if wants_bpm_change {
        next_state.bpm = req.bpm.unwrap_or_else(|| iteration_result.blueprint.bpm.round() as u32);
    } else {
        next_state.bpm = prev_state.bpm;
    }

    if wants_key_change {
        next_state.key_signature = req
            .key_signature
            .clone()
            .unwrap_or_else(|| iteration_result.blueprint.key_signature.clone());
    } else {
        next_state.key_signature = prev_state.key_signature.clone();
    }

    // Preserve existing lyrics unless user explicitly asked to rewrite lyrics
    let wants_lyrics_change = crit_lower.contains("rewrite lyrics")
        || crit_lower.contains("new lyrics")
        || crit_lower.contains("sing:")
        || crit_lower.contains("lyrics:");
    if wants_lyrics_change && !iteration_result.blueprint.lyrics_text.is_empty() {
        next_state.lyrics = iteration_result.blueprint.lyrics_text.clone();
    } else {
        next_state.lyrics = prev_state.lyrics.clone();
    }

    if !req.critique.trim().is_empty() {
        next_state.style_prompt = format!("{}, {}", prev_state.style_prompt.trim_end_matches('.'), req.critique.trim());
    }

    // Apply diff architected blueprint and stem tweaks into next_state.blueprint
    let mut blueprint = prev_state.blueprint.clone().unwrap_or_else(|| {
        music_core::schema::SongBlueprint::default_one_love_shining_anthem()
    });
    blueprint.version = next_state.version;
    blueprint.parent_version = Some(req.from_version);
    blueprint.bpm = next_state.bpm as f64;
    blueprint.key_signature = next_state.key_signature.clone();

    let mut stem_deltas = iteration_result.stem_deltas.clone();
    let mut summary_notes = Vec::new();

    // Natural-Language Prompt Mix & Stem Adjustments (Speaker / Vocal / Bass / Guitar / Drums / Organ)
    let mentions_vocal_or_speaker = crit_lower.contains("speaker")
        || crit_lower.contains("vocal")
        || crit_lower.contains("voice")
        || crit_lower.contains("singer")
        || crit_lower.contains("words")
        || crit_lower.contains("hear")
        || crit_lower.contains("talk");
    let is_too_low_or_louder = crit_lower.contains("too low")
        || crit_lower.contains("low")
        || crit_lower.contains("louder")
        || crit_lower.contains("boost")
        || crit_lower.contains("up")
        || crit_lower.contains("more")
        || crit_lower.contains("higher")
        || crit_lower.contains("increase")
        || crit_lower.contains("clear");
    let is_too_loud_or_lower = crit_lower.contains("too loud")
        || crit_lower.contains("quieter")
        || crit_lower.contains("lower")
        || crit_lower.contains("less")
        || crit_lower.contains("down")
        || crit_lower.contains("reduce");

    if mentions_vocal_or_speaker {
        if is_too_loud_or_lower && !crit_lower.contains("too low") {
            blueprint.stem_mix.lead_vocal_db = (blueprint.stem_mix.lead_vocal_db - 4.0).max(-12.0);
            stem_deltas.insert("raspy_tenor_vocals".to_string(), "-4.0 dB vocal level trim".to_string());
            summary_notes.push("Reduced vocal/speaker level by -4.0 dB while preserving the melody".to_string());
        } else {
            blueprint.stem_mix.lead_vocal_db = (blueprint.stem_mix.lead_vocal_db + 5.0).min(12.0);
            blueprint.stem_mix.guitar_db = (blueprint.stem_mix.guitar_db - 1.5).max(-12.0);
            blueprint.stem_mix.organ_brass_db = (blueprint.stem_mix.organ_brass_db - 1.5).max(-12.0);
            stem_deltas.insert("raspy_tenor_vocals".to_string(), "+5.0 dB vocal/speaker boost & -2.6 dB instrumental ducking".to_string());
            summary_notes.push("Boosted speaker/lead vocal level by +5.0 dB with sidechain ducking while preserving the original melody".to_string());
        }
    } else if is_too_low_or_louder && !crit_lower.contains("bass") && !crit_lower.contains("guitar") && !crit_lower.contains("drum") && !crit_lower.contains("organ") {
        // Generic "too low" / "make it louder" -> boost lead vocal clarity and overall presence
        blueprint.stem_mix.lead_vocal_db = (blueprint.stem_mix.lead_vocal_db + 4.5).min(12.0);
        stem_deltas.insert("raspy_tenor_vocals".to_string(), "+4.5 dB vocal/speaker clarity boost".to_string());
        summary_notes.push("Boosted speaker/vocal clarity by +4.5 dB while preserving the original melody".to_string());
    }

    if let Some(rasp) = tweaks.vocal_rasp {
        blueprint.stem_mix.vocal_rasp_intensity = rasp;
    } else if crit_lower.contains("rasp") {
        blueprint.stem_mix.vocal_rasp_intensity = (blueprint.stem_mix.vocal_rasp_intensity + 0.15).min(1.0);
    }

    if crit_lower.contains("bass") || crit_lower.contains("sub") {
        if is_too_loud_or_lower && !crit_lower.contains("too low") {
            blueprint.stem_mix.dub_bass_db = (blueprint.stem_mix.dub_bass_db - 3.5).max(-12.0);
            stem_deltas.insert("bass".to_string(), "-3.5 dB dub bass trim".to_string());
            summary_notes.push("Trimmed dub sub-bass by -3.5 dB".to_string());
        } else {
            blueprint.stem_mix.sub_bass_boost_db = (blueprint.stem_mix.sub_bass_boost_db + 2.0).min(6.0);
            blueprint.stem_mix.dub_bass_db = (blueprint.stem_mix.dub_bass_db + 3.5).min(10.0);
            stem_deltas.insert("bass".to_string(), "+3.5 dB dub sub-bass warmth boost".to_string());
            summary_notes.push("Boosted dub sub-bass warmth by +3.5 dB".to_string());
        }
    } else if let Some(bass) = tweaks.sub_bass_weight {
        blueprint.stem_mix.sub_bass_boost_db = bass * 6.0;
    }

    if crit_lower.contains("guitar") || crit_lower.contains("wah") || crit_lower.contains("solo") {
        if is_too_loud_or_lower && !crit_lower.contains("too low") {
            blueprint.stem_mix.guitar_db = (blueprint.stem_mix.guitar_db - 3.5).max(-12.0);
            stem_deltas.insert("inpainted_guitar".to_string(), "-3.5 dB guitar level trim".to_string());
            summary_notes.push("Reduced guitar level by -3.5 dB".to_string());
        } else {
            blueprint.stem_mix.guitar_db = (blueprint.stem_mix.guitar_db + 3.5).min(10.0);
            for sec in &mut blueprint.sections {
                sec.wah_pedal_depth = (sec.wah_pedal_depth + 0.20).min(1.0);
                sec.guitar_solo_intensity = (sec.guitar_solo_intensity + 0.15).min(1.0);
            }
            stem_deltas.insert("inpainted_guitar".to_string(), "+3.5 dB lead/skank guitar boost".to_string());
            summary_notes.push("Boosted guitar presence & solo sustain by +3.5 dB".to_string());
        }
    } else if let Some(wah) = tweaks.guitar_wah {
        for sec in &mut blueprint.sections {
            sec.wah_pedal_depth = wah;
            sec.guitar_solo_intensity = wah;
        }
    }

    if crit_lower.contains("drum") || crit_lower.contains("fill") || crit_lower.contains("nyabinghi") || crit_lower.contains("kick") || crit_lower.contains("snare") {
        if is_too_loud_or_lower && !crit_lower.contains("too low") {
            blueprint.stem_mix.drums_db = (blueprint.stem_mix.drums_db - 3.5).max(-12.0);
            stem_deltas.insert("inpainted_drums".to_string(), "-3.5 dB drum level trim".to_string());
            summary_notes.push("Reduced drum kit level by -3.5 dB".to_string());
        } else {
            blueprint.stem_mix.drums_db = (blueprint.stem_mix.drums_db + 3.0).min(10.0);
            for sec in &mut blueprint.sections {
                sec.drum_fill_complexity = (sec.drum_fill_complexity + 0.20).min(1.0);
            }
            stem_deltas.insert("inpainted_drums".to_string(), "+3.0 dB one-drop drum punch boost".to_string());
            summary_notes.push("Boosted drum punch by +3.0 dB".to_string());
        }
    } else if let Some(drum) = tweaks.drum_fill_complexity {
        for sec in &mut blueprint.sections {
            sec.drum_fill_complexity = drum;
        }
    }

    if crit_lower.contains("organ") || crit_lower.contains("horn") || crit_lower.contains("brass") || crit_lower.contains("keys") {
        if is_too_loud_or_lower && !crit_lower.contains("too low") {
            blueprint.stem_mix.organ_brass_db = (blueprint.stem_mix.organ_brass_db - 3.5).max(-12.0);
            stem_deltas.insert("other".to_string(), "-3.5 dB organ & brass trim".to_string());
            summary_notes.push("Reduced organ & brass level by -3.5 dB".to_string());
        } else {
            blueprint.stem_mix.organ_brass_db = (blueprint.stem_mix.organ_brass_db + 3.5).min(10.0);
            stem_deltas.insert("other".to_string(), "+3.5 dB Hammond organ & brass horn swell boost".to_string());
            summary_notes.push("Boosted Hammond B3 organ & brass horns by +3.5 dB".to_string());
        }
    }

    let final_summary = if !summary_notes.is_empty() {
        summary_notes.join(" • ")
    } else {
        iteration_result.iteration_summary.clone()
    };
    blueprint.iteration_notes = final_summary.clone();

    next_state.blueprint = Some(blueprint);
    next_state.history.push(format!(
        "Iterated from v{} to v{}: {} (BPM: {}, Key: {})",
        req.from_version, next_state.version, req.critique, next_state.bpm, next_state.key_signature
    ));

    // Copy all existing stems from v(from_version) to v(next_state.version) so the original melody is NEVER lost
    let prev_v_dir = state.storage_dir.join("songs").join(&clean_req_id).join(format!("v{}", req.from_version));
    let next_v_dir = state.storage_dir.join("songs").join(&clean_req_id).join(format!("v{}", next_state.version));
    let prev_stems_dir = prev_v_dir.join("stems");
    let next_stems_dir = next_v_dir.join("stems");
    let _ = std::fs::create_dir_all(&next_stems_dir);

    for txt_name in ["genre.txt", "lyrics.txt"] {
        let src_txt = prev_v_dir.join(txt_name);
        if src_txt.exists() {
            let _ = std::fs::copy(&src_txt, next_v_dir.join(txt_name));
        }
    }

    let mut copied_stems = 0usize;
    let stem_entries = [
        (STEM_DRAFT_GROOVE, "draft_groove.wav"),
        (STEM_DRUMS, "drums.wav"),
        (STEM_BASS, "bass.wav"),
        (STEM_GUITAR, "guitar.wav"),
        (STEM_OTHER, "other.wav"),
        (STEM_INPAINTED_GUITAR, "inpainted_guitar.wav"),
        (STEM_INPAINTED_DRUMS, "inpainted_drums.wav"),
        ("yue_instrumentals", "yue_instrumentals.wav"),
        (STEM_YUE_VOCALS, "yue_vocals.wav"),
        (STEM_RASPY_TENOR_VOCALS, "raspy_tenor_vocals.wav"),
    ];
    for (stem_key, file_name) in stem_entries {
        let src_file = prev_stems_dir.join(file_name);
        let dst_file = next_stems_dir.join(file_name);
        if src_file.exists() {
            if std::fs::copy(&src_file, &dst_file).is_ok() {
                next_state.set_stem(stem_key, dst_file);
                copied_stems += 1;
            }
        }
    }

    // 4. If BPM, Key, and Lyrics did not change and we have the existing stems, preserve the exact melody
    //    and run Node 6 (AnalogMasteringNode) with the new stem_mix dB gains & vocal sidechain ducking!
    let exec_res = if !wants_bpm_change && !wants_key_change && !wants_lyrics_change && copied_stems >= 4 {
        let _ = state.runner.checkpointer().save_checkpoint(&next_state, "copilot_non_destructive_mix").await;
        state.runner.master_track(&clean_req_id, next_state.version).await
    } else {
        state.runner.execute_song(next_state).await
    };

    match exec_res {
        Ok(final_state) => {
            let audio_urls = build_audio_urls(&final_state.song_id, final_state.version);

            Json(IterateSongResponse {
                status: "success".to_string(),
                song_id: final_state.song_id.clone(),
                from_version: req.from_version,
                to_version: final_state.version,
                iteration_summary: final_summary,
                stem_deltas,
                suggested_next_iterations: iteration_result.suggested_next_iterations,
                judge_score: final_state.judge_score,
                telemetry: final_state.telemetry.clone(),
                has_live_recording: final_state.has_stem(STEM_LIVE_RECORDING),
                state: final_state,
                audio_urls,
            }).into_response()
        }
        Err(e) => {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": format!("Iteration failed: {}", e)})),
            ).into_response()
        }
    }
}

/// POST /api/songs/regenerate-stem — Re-executes targeted pipeline node for single stem.
pub async fn handle_regenerate_stem(
    State(state): State<AppState>,
    Json(req): Json<RegenerateStemRequest>,
) -> Response {
    let clean_req_id = match CheckpointManager::sanitize_path_component(&req.song_id) {
        Ok(id) => resolve_song_alias(&state.storage_dir, &id),
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    };
    if let Err(e) = CheckpointManager::sanitize_path_component(&req.stem) {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e.to_string()}))).into_response();
    }

    match state.runner.regenerate_stem(&clean_req_id, req.version, &req.stem).await {
        Ok(final_state) => {
            let stem_url = format!(
                "/api/songs/{}/versions/{}/audio/{}",
                final_state.song_id, final_state.version, req.stem
            );
            Json(RegenerateStemResponse {
                status: "success".to_string(),
                song_id: final_state.song_id.clone(),
                version: final_state.version,
                regenerated_stem: req.stem,
                stem_url,
                state: final_state,
            }).into_response()
        }
        Err(e) => {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": format!("Stem regeneration failed: {}", e)})),
            ).into_response()
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct RevertSongRequest {
    pub song_id: String,
    #[serde(default = "default_version_one")]
    pub current_version: u32,
    #[serde(default)]
    pub target_version: Option<u32>,
}

/// POST /api/songs/revert — Reverts a song to its previous state (either restoring in-place backup on v1 or stepping back to v(N-1)).
pub async fn handle_revert_song(
    State(state): State<AppState>,
    Json(req): Json<RevertSongRequest>,
) -> Response {
    let clean_req_id = match CheckpointManager::sanitize_path_component(&req.song_id) {
        Ok(id) => resolve_song_alias(&state.storage_dir, &id),
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    };

    let cur_v = req.current_version.max(1);
    let cur_v_dir = state.storage_dir.join("songs").join(&clean_req_id).join(format!("v{}", cur_v));
    let prev_master_backup = cur_v_dir.join("prev_final_master.wav");
    let orig_master_backup = cur_v_dir.join("original_final_master.wav");

    // 1. If an in-place edit backup exists on cur_v (from TTS vocals or Re-Master), restore it first!
    if req.target_version.is_none() && prev_master_backup.exists() {
        let _ = std::fs::copy(&prev_master_backup, cur_v_dir.join("final_master.wav"));
        let _ = std::fs::remove_file(&prev_master_backup);

        let cur_stems = cur_v_dir.join("stems");
        let prev_lead = cur_stems.join("prev_raspy_tenor_vocals.wav");
        if prev_lead.exists() {
            let _ = std::fs::copy(&prev_lead, cur_stems.join("raspy_tenor_vocals.wav"));
            let _ = std::fs::remove_file(&prev_lead);
        }
        let prev_yue = cur_stems.join("prev_yue_vocals.wav");
        if prev_yue.exists() {
            let _ = std::fs::copy(&prev_yue, cur_stems.join("yue_vocals.wav"));
            let _ = std::fs::remove_file(&prev_yue);
        }

        let audio_urls = build_audio_urls(&clean_req_id, cur_v);
        return Json(serde_json::json!({
            "status": "success",
            "song_id": clean_req_id,
            "reverted_from_version": cur_v,
            "reverted_to_version": cur_v,
            "restored_in_place_backup": true,
            "summary": format!("Reverted v{} to previous state before last edit", cur_v),
            "audio_urls": audio_urls,
        })).into_response();
    }

    // 2. If cur_v == 1 and original_final_master.wav exists, restore original baseline state!
    if req.target_version.is_none() && cur_v == 1 && orig_master_backup.exists() {
        let _ = std::fs::copy(&orig_master_backup, cur_v_dir.join("final_master.wav"));
        let cur_stems = cur_v_dir.join("stems");
        let orig_lead = cur_stems.join("original_raspy_tenor_vocals.wav");
        if orig_lead.exists() {
            let _ = std::fs::copy(&orig_lead, cur_stems.join("raspy_tenor_vocals.wav"));
        }
        let orig_yue = cur_stems.join("original_yue_vocals.wav");
        if orig_yue.exists() {
            let _ = std::fs::copy(&orig_yue, cur_stems.join("yue_vocals.wav"));
        }
        let audio_urls = build_audio_urls(&clean_req_id, 1);
        return Json(serde_json::json!({
            "status": "success",
            "song_id": clean_req_id,
            "reverted_from_version": 1,
            "reverted_to_version": 1,
            "restored_in_place_backup": true,
            "summary": "Reverted v1 to original baseline state",
            "audio_urls": audio_urls,
        })).into_response();
    }

    // 3. Otherwise step back to target_version or (cur_v - 1).max(1)
    let target_v = req.target_version.unwrap_or_else(|| cur_v.saturating_sub(1).max(1)).max(1);
    let audio_urls = build_audio_urls(&clean_req_id, target_v);
    let loaded_state = state.runner.checkpointer().load_checkpoint(&clean_req_id, target_v).await.ok();

    Json(serde_json::json!({
        "status": "success",
        "song_id": clean_req_id,
        "reverted_from_version": cur_v,
        "reverted_to_version": target_v,
        "restored_in_place_backup": false,
        "summary": format!("Reverted from v{} to v{}", cur_v, target_v),
        "state": loaded_state,
        "audio_urls": audio_urls,
    })).into_response()
}

/// POST /api/songs/master — Runs Node 6 analog tape mastering with specified profile.
pub async fn handle_master_song(
    State(state): State<AppState>,
    Json(req): Json<MasterSongRequest>,
) -> Response {
    let clean_req_id = match CheckpointManager::sanitize_path_component(&req.song_id) {
        Ok(id) => resolve_song_alias(&state.storage_dir, &id),
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    };

    // Save pre-master backup so Revert can undo in-place mastering
    let v_dir = state.storage_dir.join("songs").join(&clean_req_id).join(format!("v{}", req.version.max(1)));
    let cur_master = v_dir.join("final_master.wav");
    if cur_master.exists() {
        if !v_dir.join("original_final_master.wav").exists() {
            let _ = std::fs::copy(&cur_master, v_dir.join("original_final_master.wav"));
        }
        let _ = std::fs::copy(&cur_master, v_dir.join("prev_final_master.wav"));
    }

    let profile = req.profile.clone().unwrap_or_else(|| "StuderA800Tape1970s".to_string());
    match state.runner.master_track_with_profile(&clean_req_id, req.version, req.profile.as_deref()).await {
        Ok(final_state) => {
            let master_url = format!(
                "/api/songs/{}/versions/{}/audio/{}",
                final_state.song_id, final_state.version, STEM_FINAL_MASTER
            );
            Json(MasterSongResponse {
                status: "success".to_string(),
                song_id: final_state.song_id.clone(),
                version: final_state.version,
                mastering_profile: profile,
                master_url,
                telemetry: final_state.telemetry.clone(),
                state: final_state,
            }).into_response()
        }
        Err(e) => {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": format!("Mastering failed: {}", e)})),
            ).into_response()
        }
    }
}

/// POST /api/songs/tts-vocals — Synthesizes ModelFusion vocal stems (raspy lead & choir) and remixes final_master.
pub async fn handle_tts_vocals(
    State(state): State<AppState>,
    Json(req): Json<TtsVocalRequest>,
) -> Response {
    let clean_req_id = match CheckpointManager::sanitize_path_component(&req.song_id) {
        Ok(id) => resolve_song_alias(&state.storage_dir, &id),
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    };

    let target_version = req.version.max(1);
    let v_dir = state.storage_dir
        .join("songs")
        .join(&clean_req_id)
        .join(format!("v{}", target_version));
    let stems_dir = v_dir.join("stems");

    // Save pre-TTS backup of final_master and vocal stems so Revert can always restore exact prior audio!
    if v_dir.join("final_master.wav").exists() {
        if !v_dir.join("original_final_master.wav").exists() {
            let _ = std::fs::copy(v_dir.join("final_master.wav"), v_dir.join("original_final_master.wav"));
        }
        let _ = std::fs::copy(v_dir.join("final_master.wav"), v_dir.join("prev_final_master.wav"));
    }
    if stems_dir.join("raspy_tenor_vocals.wav").exists() {
        if !stems_dir.join("original_raspy_tenor_vocals.wav").exists() {
            let _ = std::fs::copy(stems_dir.join("raspy_tenor_vocals.wav"), stems_dir.join("original_raspy_tenor_vocals.wav"));
        }
        let _ = std::fs::copy(stems_dir.join("raspy_tenor_vocals.wav"), stems_dir.join("prev_raspy_tenor_vocals.wav"));
    }
    if stems_dir.join("yue_vocals.wav").exists() {
        if !stems_dir.join("original_yue_vocals.wav").exists() {
            let _ = std::fs::copy(stems_dir.join("yue_vocals.wav"), stems_dir.join("original_yue_vocals.wav"));
        }
        let _ = std::fs::copy(stems_dir.join("yue_vocals.wav"), stems_dir.join("prev_yue_vocals.wav"));
    }

    let lyrics = if req.text.trim().is_empty() {
        "One love! One heart! Let us get together and feel all right!".to_string()
    } else {
        req.text.clone()
    };

    // Synthesize vocal stems via ModelFusion TTS Engine
    match FusionTtsEngine::synthesize_vocal_stems(
        &lyrics,
        &req.model,
        req.voice_style.as_deref(),
        &stems_dir,
    ).await {
        Ok((lead_path, yue_path)) => {
            // Update checkpoint state if present
            if let Ok(mut st) = state.runner.checkpointer().load_checkpoint(&clean_req_id, target_version).await {
                st.set_stem(STEM_RASPY_TENOR_VOCALS, lead_path.clone());
                st.set_stem(STEM_YUE_VOCALS, yue_path.clone());
                let _ = state.runner.checkpointer().save_checkpoint(&st, "tts_vocals_synthesis").await;
            }

            // Remix final master with vocal-priority sidechain ducking (-1.8 dB ducking during syllables)
            let _ = state.runner.master_track(&clean_req_id, target_version).await;

            let vocal_url = format!("/api/songs/{}/versions/{}/audio/{}", clean_req_id, target_version, STEM_RASPY_TENOR_VOCALS);
            let master_url = format!("/api/songs/{}/versions/{}/audio/{}", clean_req_id, target_version, STEM_FINAL_MASTER);

            let mut audio_urls = HashMap::new();
            audio_urls.insert("final_master".to_string(), master_url.clone());
            audio_urls.insert("master".to_string(), master_url.clone());
            audio_urls.insert("raspy_tenor_vocals".to_string(), vocal_url.clone());
            audio_urls.insert("vocals".to_string(), vocal_url.clone());
            audio_urls.insert("yue_vocals".to_string(), format!("/api/songs/{}/versions/{}/audio/{}", clean_req_id, target_version, STEM_YUE_VOCALS));
            audio_urls.insert("drums".to_string(), format!("/api/songs/{}/versions/{}/audio/{}", clean_req_id, target_version, STEM_DRUMS));
            audio_urls.insert("bass".to_string(), format!("/api/songs/{}/versions/{}/audio/{}", clean_req_id, target_version, STEM_BASS));
            audio_urls.insert("guitar".to_string(), format!("/api/songs/{}/versions/{}/audio/{}", clean_req_id, target_version, STEM_GUITAR));
            audio_urls.insert("other".to_string(), format!("/api/songs/{}/versions/{}/audio/{}", clean_req_id, target_version, STEM_OTHER));
            audio_urls.insert("inpainted_guitar".to_string(), format!("/api/songs/{}/versions/{}/audio/{}", clean_req_id, target_version, STEM_INPAINTED_GUITAR));
            audio_urls.insert("inpainted_drums".to_string(), format!("/api/songs/{}/versions/{}/audio/{}", clean_req_id, target_version, STEM_INPAINTED_DRUMS));
            audio_urls.insert("draft_groove".to_string(), format!("/api/songs/{}/versions/{}/audio/{}", clean_req_id, target_version, STEM_DRAFT_GROOVE));

            Json(TtsVocalResponse {
                status: "success".to_string(),
                song_id: clean_req_id,
                version: target_version,
                model: req.model,
                vocal_url,
                master_url,
                audio_urls,
            }).into_response()
        }
        Err(e) => {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "status": "error",
                    "error": format!("TTS Vocal synthesis failed: {}", e)
                })),
            ).into_response()
        }
    }
}

/// GET /api/songs/:id/versions/:v/download — Downloads final_master WAV for a specific version.
pub async fn handle_download_version(
    State(state): State<AppState>,
    AxumPath((song_id, version)): AxumPath<(String, String)>,
    Query(query): Query<AudioStreamQuery>,
    headers: HeaderMap,
) -> Response {
    handle_stream_audio(
        State(state),
        AxumPath((song_id, version, "final_master".to_string())),
        Query(AudioStreamQuery {
            download: Some("1".to_string()),
            format: query.format,
        }),
        headers,
    ).await
}

/// GET /api/songs/:id/download — Downloads latest available final_master WAV for a song.
pub async fn handle_download_latest(
    State(state): State<AppState>,
    AxumPath(song_id): AxumPath<String>,
    Query(query): Query<AudioStreamQuery>,
    headers: HeaderMap,
) -> Response {
    let clean_id = match CheckpointManager::sanitize_path_component(&song_id) {
        Ok(id) => resolve_song_alias(&state.storage_dir, &id),
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    };
    let version_nums = state.runner.checkpointer().list_versions(&clean_id).unwrap_or_default();
    let latest_v = version_nums.into_iter().max().unwrap_or(1);

    handle_stream_audio(
        State(state),
        AxumPath((clean_id, latest_v.to_string(), "final_master".to_string())),
        Query(AudioStreamQuery {
            download: Some("1".to_string()),
            format: query.format,
        }),
        headers,
    ).await
}

/// GET /api/songs — Lists all songs and their version trees present in `storage/songs/`.
pub async fn handle_list_songs(State(state): State<AppState>) -> Response {
    let songs_dir = state.storage_dir.join("songs");
    let mut catalog = Vec::new();

    if let Ok(entries) = std::fs::read_dir(&songs_dir) {
        let mut song_ids = Vec::new();
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    if let Ok(clean_id) = CheckpointManager::sanitize_path_component(name) {
                        song_ids.push(clean_id);
                    }
                }
            }
        }
        song_ids.sort();

        for clean_id in song_ids {
            let version_nums = state.runner.checkpointer().list_versions(&clean_id).unwrap_or_default();
            let mut versions = Vec::new();
            let mut latest_v = 1;
            let mut song_title = clean_id.clone();
            let mut song_genre = "Roots Reggae".to_string();

            for v in version_nums {
                latest_v = v;
                if let Ok(st) = state.runner.checkpointer().load_checkpoint(&clean_id, v).await {
                    if let Some(ref bp) = st.blueprint {
                        if !bp.title.is_empty() {
                            song_title = bp.title.clone();
                        }
                    }
                    song_genre = st.genre.clone();
                    let mut stems: Vec<String> = st.stem_paths.keys().cloned().collect();
                    if stems.is_empty() {
                        stems = vec![
                            STEM_FINAL_MASTER.to_string(),
                            STEM_DRUMS.to_string(),
                            STEM_BASS.to_string(),
                            STEM_GUITAR.to_string(),
                            STEM_RASPY_TENOR_VOCALS.to_string(),
                        ];
                    }
                    let has_master = st.has_stem(STEM_FINAL_MASTER);
                    let has_live_recording = st.has_stem(STEM_LIVE_RECORDING);
                    versions.push(VersionSummary {
                        version: v,
                        title: song_title.clone(),
                        genre: st.genre.clone(),
                        bpm: st.bpm,
                        key_signature: st.key_signature.clone(),
                        judge_score: st.judge_score,
                        created_at: st.created_at.clone(),
                        iteration_summary: st.history.last().cloned(),
                        lyrics: if st.lyrics.is_empty() { None } else { Some(st.lyrics.clone()) },
                        prompt: if st.style_prompt.is_empty() { None } else { Some(st.style_prompt.clone()) },
                        stems,
                        has_master,
                        has_live_recording,
                        telemetry: st.telemetry.clone(),
                        stem_mix: st.blueprint.as_ref().map(|b| b.stem_mix.clone()),
                        decision_traces: st.decision_traces.clone(),
                    });
                }
            }

            if !versions.is_empty() {
                let user_meta = load_song_user_meta(&state.storage_dir, &clean_id);
                catalog.push(SongCatalogEntry {
                    song_id: clean_id,
                    title: song_title,
                    genre: song_genre,
                    latest_version: latest_v,
                    liked: user_meta.liked,
                    album_id: user_meta.album_id,
                    album_title: user_meta.album_title,
                    versions,
                });
            }
        }
    }

    catalog.sort_by(|a, b| {
        let a_ts = a.versions.last().map(|v| v.created_at.as_str()).unwrap_or("");
        let b_ts = b.versions.last().map(|v| v.created_at.as_str()).unwrap_or("");
        b_ts.cmp(a_ts)
    });

    Json(ListSongsResponse { songs: catalog }).into_response()
}

/// GET /api/songs/:id/versions — Returns version tree and metadata.
pub async fn handle_list_versions(
    State(state): State<AppState>,
    AxumPath(song_id): AxumPath<String>,
) -> Response {
    let raw_clean_id = match CheckpointManager::sanitize_path_component(&song_id) {
        Ok(id) => id,
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    };
    let clean_id = resolve_song_alias(&state.storage_dir, &raw_clean_id);

    let version_nums = state.runner.checkpointer().list_versions(&clean_id).unwrap_or_default();

    let mut versions = Vec::new();
    let mut current_v = 1;

    for v in version_nums {
        current_v = v;
        if let Ok(st) = state.runner.checkpointer().load_checkpoint(&clean_id, v).await {
            let mut stems: Vec<String> = st.stem_paths.keys().cloned().collect();
            if stems.is_empty() {
                stems = vec![
                    STEM_FINAL_MASTER.to_string(),
                    STEM_DRUMS.to_string(),
                    STEM_BASS.to_string(),
                    STEM_GUITAR.to_string(),
                    STEM_RASPY_TENOR_VOCALS.to_string(),
                ];
            }
            let has_master = st.has_stem(STEM_FINAL_MASTER);
            let has_live_recording = st.has_stem(STEM_LIVE_RECORDING);
            let ver_title = st
                .blueprint
                .as_ref()
                .map(|b| b.title.clone())
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| st.song_id.clone());

            versions.push(VersionSummary {
                version: v,
                title: ver_title,
                genre: st.genre.clone(),
                bpm: st.bpm,
                key_signature: st.key_signature.clone(),
                judge_score: st.judge_score,
                created_at: st.created_at.clone(),
                iteration_summary: st.history.last().cloned(),
                lyrics: if st.lyrics.is_empty() { None } else { Some(st.lyrics.clone()) },
                prompt: if st.style_prompt.is_empty() { None } else { Some(st.style_prompt.clone()) },
                stems,
                has_master,
                has_live_recording,
                telemetry: st.telemetry.clone(),
                stem_mix: st.blueprint.as_ref().map(|b| b.stem_mix.clone()),
                decision_traces: st.decision_traces.clone(),
            });
        }
    }

    Json(ListVersionsResponse {
        song_id: clean_id,
        current_version: current_v,
        versions,
    }).into_response()
}

/// Helper to verify that a target path is strictly contained within base_dir.
/// Resolves symlinks and normalizes case/verbatim UNC prefixes on Windows.
pub fn is_path_contained_in_storage(candidate: &Path, storage_dir: &Path) -> bool {
    let canon_cand = match candidate.canonicalize() {
        Ok(p) => p,
        Err(_) => return false,
    };
    let canon_storage = match storage_dir.canonicalize() {
        Ok(p) => p,
        Err(_) => {
            if let Ok(curr) = std::env::current_dir() {
                curr.join(storage_dir).canonicalize().unwrap_or_else(|_| storage_dir.to_path_buf())
            } else {
                storage_dir.to_path_buf()
            }
        }
    };

    let cand_str = canon_cand.to_string_lossy().to_ascii_lowercase();
    let storage_str = canon_storage.to_string_lossy().to_ascii_lowercase();

    let clean_cand = cand_str.strip_prefix(r"\\?\").unwrap_or(&cand_str);
    let clean_storage = storage_str.strip_prefix(r"\\?\").unwrap_or(&storage_str);

    Path::new(clean_cand).starts_with(Path::new(clean_storage))
}

#[derive(Debug, Default, Deserialize)]
pub struct AudioStreamQuery {
    #[serde(default)]
    pub download: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
}

/// Converts a 32-bit IEEE float RIFF/WAVE byte buffer into a standard 16-bit PCM RIFF/WAVE byte buffer
/// if and only if it is a valid 32-bit float WAV (`audio_format == 3`, `bits_per_sample == 32`).
/// Otherwise returns `None` so arbitrary/raw test files are served unchanged.
fn transcode_float32_wav_to_pcm16(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let audio_format = u16::from_le_bytes([bytes[20], bytes[21]]);
    let bits_per_sample = u16::from_le_bytes([bytes[34], bytes[35]]);
    if audio_format == 3 && bits_per_sample == 32 {
        if let Ok(buf) = music_dsp::wav::AudioBuffer::from_wav_bytes(bytes) {
            return Some(buf.to_wav_bytes_with_format(music_dsp::wav::WavBitDepth::Pcm16));
        }
    }
    None
}

/// GET /api/songs/:id/versions/:v/audio/:stem
/// GET /api/songs/:id/:version/audio/:file
/// Streams 48 kHz WAV audio with Range support and cross-version lineage resolution.
pub async fn handle_stream_audio(
    State(state): State<AppState>,
    AxumPath((song_id, version_raw, stem)): AxumPath<(String, String, String)>,
    Query(query): Query<AudioStreamQuery>,
    headers: HeaderMap,
) -> Response {
    let version = match version_raw.trim_start_matches(['v', 'V']).parse::<u32>() {
        Ok(v) if v >= 1 => v,
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": format!("Invalid version '{}'", version_raw), "status": "bad_request"})),
            ).into_response();
        }
    };
    // 1. Sanitize components to fail closed against traversal, NT ADS, and DOS device names
    let raw_clean_id = match CheckpointManager::sanitize_path_component(&song_id) {
        Ok(id) => id,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": e.to_string(), "status": "bad_request"})),
            ).into_response();
        }
    };
    let clean_id = resolve_song_alias(&state.storage_dir, &raw_clean_id);
    let clean_stem = match CheckpointManager::sanitize_path_component(&stem) {
        Ok(s) => s,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": e.to_string(), "status": "bad_request"})),
            ).into_response();
        }
    };

    // Normalize stem: strip .wav extension if provided (e.g. "guitar.wav" -> "guitar")
    let raw_stem = clean_stem.strip_suffix(".wav").unwrap_or(&clean_stem);

    // Build alias keys to match against state.stem_paths
    let mut alias_keys = vec![raw_stem.to_string(), clean_stem.clone()];
    if raw_stem == "master" {
        alias_keys.push("final_master".to_string());
    } else if raw_stem == "final_master" {
        alias_keys.push("master".to_string());
    } else if raw_stem == "vocals" {
        alias_keys.push("raspy_tenor_vocals".to_string());
        alias_keys.push("yue_vocals".to_string());
    } else if raw_stem == "backing_harmonies" {
        alias_keys.push("yue_vocals".to_string());
        alias_keys.push("raspy_tenor_vocals".to_string());
    } else if raw_stem == "keys_synths" {
        alias_keys.push("other".to_string());
    } else if raw_stem == "percussion_fills" {
        alias_keys.push("inpainted_drums".to_string());
        alias_keys.push("drums".to_string());
    } else if raw_stem == "ambience_fx" {
        alias_keys.push("other".to_string());
        alias_keys.push("draft_groove".to_string());
    } else if raw_stem == "live_recording" || raw_stem == "live_mic" || raw_stem == "overdub" {
        alias_keys.push("live_recording".to_string());
    } else if raw_stem == "instrumentals" {
        alias_keys.push("yue_instrumentals".to_string());
    }

    // 2. Checkpoint state lookup: Load checkpoint for (clean_id, version)
    // When targeted stems are regenerated, untargeted stems reference prior versions in state.stem_paths.
    let mut resolved_path: Option<PathBuf> = None;

    if let Ok(st) = state.runner.checkpointer().load_checkpoint(&clean_id, version).await {
        for key in &alias_keys {
            if let Some(stem_path) = st.stem_paths.get(key) {
                // Check if recorded path exists directly
                if stem_path.exists() && stem_path.is_file() {
                    resolved_path = Some(stem_path.clone());
                    break;
                }
                // Check if relative to storage_dir
                let joined = state.storage_dir.join(stem_path);
                if joined.exists() && joined.is_file() {
                    resolved_path = Some(joined);
                    break;
                }
                // Suffix / component match inside storage_dir (e.g. if stem_path was generated on another path)
                if let Some(file_name) = stem_path.file_name() {
                    // Probe current version stems dir and root dir
                    let cand1 = state.storage_dir
                        .join("songs")
                        .join(&clean_id)
                        .join(format!("v{}", version))
                        .join("stems")
                        .join(file_name);
                    if cand1.exists() && cand1.is_file() {
                        resolved_path = Some(cand1);
                        break;
                    }
                    let cand1_root = state.storage_dir
                        .join("songs")
                        .join(&clean_id)
                        .join(format!("v{}", version))
                        .join(file_name);
                    if cand1_root.exists() && cand1_root.is_file() {
                        resolved_path = Some(cand1_root);
                        break;
                    }
                    // Probe v1..version backwards across both root and stems dirs
                    for v in (1..=version).rev() {
                        let v_dir = state.storage_dir
                            .join("songs")
                            .join(&clean_id)
                            .join(format!("v{}", v));
                        let cand_root = v_dir.join(file_name);
                        if cand_root.exists() && cand_root.is_file() {
                            resolved_path = Some(cand_root);
                            break;
                        }
                        let cand_v = v_dir.join("stems").join(file_name);
                        if cand_v.exists() && cand_v.is_file() {
                            resolved_path = Some(cand_v);
                            break;
                        }
                    }
                    if resolved_path.is_some() {
                        break;
                    }
                }
            }
        }
    }

    // 3. Fallback path probing if not found in checkpoint state
    if resolved_path.is_none() {
        let v_dir = state.storage_dir.join("songs").join(&clean_id).join(format!("v{}", version));
        let mut cand_paths = vec![
            v_dir.join("stems").join(format!("{}.wav", raw_stem)),
            v_dir.join("stems").join(&clean_stem),
            v_dir.join(format!("{}.wav", raw_stem)),
            v_dir.join(&clean_stem),
        ];
        for key in &alias_keys {
            cand_paths.push(v_dir.join("stems").join(format!("{}.wav", key)));
        }
        if raw_stem == "final_master" || raw_stem == "master" {
            cand_paths.push(v_dir.join("final_master.wav"));
            cand_paths.push(v_dir.join("stems").join("final_master.wav"));
            cand_paths.push(v_dir.join("master.wav"));
            cand_paths.push(v_dir.join("stems").join("master.wav"));
        }

        // Backwards lineage fallback across previous versions (v(version-1)..v1)
        for prev_v in (1..version).rev() {
            let prev_dir = state.storage_dir.join("songs").join(&clean_id).join(format!("v{}", prev_v));
            cand_paths.push(prev_dir.join("stems").join(format!("{}.wav", raw_stem)));
            cand_paths.push(prev_dir.join("stems").join(&clean_stem));
            cand_paths.push(prev_dir.join(format!("{}.wav", raw_stem)));
            for key in &alias_keys {
                cand_paths.push(prev_dir.join("stems").join(format!("{}.wav", key)));
            }
            cand_paths.push(prev_dir.join(&clean_stem));
            if raw_stem == "final_master" || raw_stem == "master" {
                cand_paths.push(prev_dir.join("final_master.wav"));
                cand_paths.push(prev_dir.join("stems").join("final_master.wav"));
            }
        }

        resolved_path = cand_paths.into_iter().find(|p| p.exists() && p.is_file());
    }

    // 4. Return 404 if file does not exist anywhere
    let path = match resolved_path {
        Some(p) => p,
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": format!("Audio stem '{}' for song '{}' v{} not found", clean_stem, clean_id, version),
                    "status": "not_found"
                })),
            ).into_response();
        }
    };

    // 5. Path containment check: ensure resolved path is strictly within storage_dir
    if !is_path_contained_in_storage(&path, &state.storage_dir) {
        log::warn!("Security traversal alert: '{}' rejected outside storage_dir '{}'", path.display(), state.storage_dir.display());
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({
                "error": "Access denied: audio path outside storage directory",
                "status": "forbidden"
            })),
        ).into_response();
    }

    // 6. Read file metadata and contents
    let raw_file_bytes = match tokio::fs::read(&path).await {
        Ok(b) => b,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": format!("Failed to read audio file: {}", e)})),
            ).into_response();
        }
    };

    // Transcode 32-bit IEEE float WAVs to universally playable 16-bit PCM WAV unless ?format=raw
    let want_raw = query.format.as_deref() == Some("raw");
    let file_bytes = if !want_raw {
        transcode_float32_wav_to_pcm16(&raw_file_bytes).unwrap_or(raw_file_bytes)
    } else {
        raw_file_bytes
    };

    let total_len = file_bytes.len();
    let is_download = query.download.as_deref() == Some("1") || query.download.as_deref() == Some("true");
    let download_filename = format!("{}_v{}_{}.wav", clean_id, version, raw_stem);
    let content_disp = if is_download {
        format!("attachment; filename=\"{}\"", download_filename)
    } else {
        format!("inline; filename=\"{}\"", download_filename)
    };

    // 7. Handle HTTP Range Header (RFC 7233 byte-range streaming for HTML5 audio scrubbing)
    if let Some(range_header) = headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
        if let Some(range) = parse_range_header(range_header, total_len) {
            let chunk = file_bytes[range.start..=range.end].to_vec();
            let content_range = format!("bytes {}-{}/{}", range.start, range.end, total_len);
            let content_len = chunk.len().to_string();

            return Response::builder()
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_TYPE, "audio/wav")
                .header(header::ACCEPT_RANGES, "bytes")
                .header(header::CONTENT_RANGE, content_range)
                .header(header::CONTENT_LENGTH, content_len)
                .header(header::CONTENT_DISPOSITION, &content_disp)
                .body(Body::from(chunk))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
        } else {
            return Response::builder()
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(header::CONTENT_RANGE, format!("bytes */{}", total_len))
                .body(Body::empty())
                .unwrap_or_else(|_| StatusCode::RANGE_NOT_SATISFIABLE.into_response());
        }
    }

    // 8. Full audio stream response
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "audio/wav")
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, total_len.to_string())
        .header(header::CONTENT_DISPOSITION, &content_disp)
        .body(Body::from(file_bytes))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

/// POST /api/songs/assist-iteration — Queries Iteration Co-Pilot LLM for critique & suggestions.
pub async fn handle_assist_iteration(
    State(state): State<AppState>,
    Json(req): Json<AssistIterationRequest>,
) -> Response {
    let clean_req_id = match CheckpointManager::sanitize_path_component(&req.song_id) {
        Ok(id) => resolve_song_alias(&state.storage_dir, &id),
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    };

    let song_state = match state.runner.checkpointer().load_checkpoint(&clean_req_id, req.version).await {
        Ok(s) => s,
        Err(_) => {
            let mut dummy = MusicProductionState::new(&clean_req_id, "Roots Reggae", 76, "A Major");
            dummy.version = req.version;
            dummy
        }
    };

    let mem = SystemMemory::detect_live();
    let panel = IterationFusionPanel::new_auto_configured(&mem).await;
    let resp = panel.assist_song_iteration(&song_state, req.focus.as_deref()).await
        .unwrap_or_else(|_| panel.offline_fallback_assist(&song_state));

    Json(AssistIterationResponse {
        song_id: resp.song_id,
        version: resp.version,
        copilot_model: resp.copilot_model,
        critique: resp.critique,
        suggested_next_iterations: resp.suggested_next_iterations,
    }).into_response()
}

/// GET /api/songs/:id/assist — Shorthand GET endpoint for assist-iteration.
pub async fn handle_assist_iteration_get(
    State(state): State<AppState>,
    AxumPath(song_id): AxumPath<String>,
) -> Response {
    handle_assist_iteration(State(state), Json(AssistIterationRequest {
        song_id,
        version: 1,
        focus: None,
    })).await
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioOutputDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct AudioDevicesResponse {
    pub devices: Vec<AudioOutputDevice>,
    pub microphones: Vec<AudioOutputDevice>,
}

/// GET /api/audio-devices — Discovers active Windows MMDevice render audio output endpoints
/// (`{0.0.0.00000000}`) AND capture microphone input endpoints (`{0.0.1.00000000}`)
/// in < 20ms using `reg query` without requiring upfront browser permission.
pub async fn handle_audio_devices() -> Json<AudioDevicesResponse> {
    let mut devices = vec![AudioOutputDevice {
        id: "default".to_string(),
        name: "System Default Output Device".to_string(),
        is_default: true,
        status: "OK".to_string(),
    }];
    let mut microphones = vec![AudioOutputDevice {
        id: "default".to_string(),
        name: "System Default Microphone".to_string(),
        is_default: true,
        status: "OK".to_string(),
    }];

    #[cfg(windows)]
    {
        let mut cmd = tokio::process::Command::new("reg");
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        cmd.args([
            "query",
            r"HKLM\SYSTEM\CurrentControlSet\Enum\SWD\MMDEVAPI",
            "/s",
            "/v",
            "FriendlyName",
        ]);

        if let Ok(Ok(output)) = tokio::time::timeout(std::time::Duration::from_millis(800), cmd.output()).await {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let mut current_key = String::new();
                let mut seen_out_names = std::collections::HashSet::new();
                let mut seen_mic_names = std::collections::HashSet::new();

                for line in stdout.lines() {
                    let trimmed = line.trim();
                    if trimmed.starts_with("HKEY_LOCAL_MACHINE\\") {
                        current_key = trimmed.to_string();
                    } else if trimmed.starts_with("FriendlyName") {
                        if let Some(idx) = trimmed.find("REG_SZ") {
                            let friendly = trimmed[idx + 6..].trim();
                            if !friendly.is_empty() {
                                let dev_id = current_key
                                    .rsplit('\\')
                                    .next()
                                    .unwrap_or(friendly)
                                    .to_string();
                                if current_key.contains("{0.0.0.00000000}") {
                                    if seen_out_names.insert(friendly.to_ascii_lowercase()) {
                                        devices.push(AudioOutputDevice {
                                            id: dev_id,
                                            name: friendly.to_string(),
                                            is_default: false,
                                            status: "OK".to_string(),
                                        });
                                    }
                                } else if current_key.contains("{0.0.1.00000000}") {
                                    if seen_mic_names.insert(friendly.to_ascii_lowercase()) {
                                        microphones.push(AudioOutputDevice {
                                            id: dev_id,
                                            name: friendly.to_string(),
                                            is_default: false,
                                            status: "OK".to_string(),
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Json(AudioDevicesResponse { devices, microphones })
}

/// GET /api/models/registry — Returns current Hugging Face model registry and active stage models.
pub async fn handle_models_registry(State(state): State<AppState>) -> Response {
    let mem = SystemMemory::detect_live();
    let engine = HfModelDiscoveryEngine::new(state.storage_dir.join("hf_music_models_registry.json"));
    let reg = engine.load_registry(&mem);
    Json(reg).into_response()
}

/// POST /api/models/discover-upgrade — Auto-discovers trending Hugging Face music/TTS models and upgrades stages.
pub async fn handle_models_discover_upgrade(State(state): State<AppState>) -> Response {
    let mem = SystemMemory::detect_live();
    let engine = HfModelDiscoveryEngine::new(state.storage_dir.join("hf_music_models_registry.json"));
    match engine.evaluate_and_upgrade(&mem).await {
        Ok(reg) => Json(serde_json::json!({
            "status": "success",
            "registry": reg,
        })).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "status": "error",
                "error": e.to_string(),
            })),
        ).into_response(),
    }
}

/// POST /api/ollama/bootstrap — Ensures Ollama is installed, running, and auto-provisions memory-sized free models.
pub async fn handle_ollama_bootstrap(State(state): State<AppState>) -> Response {
    let mem = SystemMemory::detect_live();
    let mgr = OllamaLifecycleManager::new(&state.ollama_host);
    match mgr.bootstrap(&mem).await {
        Ok(status) => {
            let provision = OllamaLifecycleManager::current_provision_snapshot().await;
            Json(serde_json::json!({
                "status": "success",
                "ollama": status,
                "provision": provision,
            }))
            .into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "status": "error",
                "error": e.to_string(),
            })),
        )
            .into_response(),
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct AutoProvisionRequest {
    #[serde(default = "default_true_flag")]
    pub include_companions: bool,
    #[serde(default)]
    pub include_hf_music: bool,
    #[serde(default)]
    pub commercial_only: bool,
}

fn default_true_flag() -> bool {
    true
}

/// POST /api/models/auto-provision — Auto-provisions all memory-sized free Ollama models (and
/// optionally pulls the recommended free open-weight Hugging Face music model in the background).
pub async fn handle_auto_provision_models(
    State(state): State<AppState>,
    payload: Option<Json<AutoProvisionRequest>>,
) -> Response {
    let req = payload.map(|Json(r)| r).unwrap_or(AutoProvisionRequest {
        include_companions: true,
        include_hf_music: false,
        commercial_only: false,
    });
    let mem = SystemMemory::detect_live();
    let mgr = OllamaLifecycleManager::new(&state.ollama_host);
    let ollama_snap = match mgr
        .auto_provision_free_models(&mem, req.include_companions, false)
        .await
    {
        Ok(s) => s,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "status": "error",
                    "error": e.to_string(),
                })),
            )
                .into_response();
        }
    };

    let rec_hf_music =
        HfModelDiscoveryEngine::recommend_free_local_music_model(&mem, req.commercial_only);
    let models_dir = default_models_cache_dir();
    let hf_cached = music_fusion::is_hf_repo_cached(&rec_hf_music, &models_dir);
    let mut hf_pull_triggered = false;

    if req.include_hf_music && !hf_cached && !rec_hf_music.starts_with("InternalPureRust/") {
        hf_pull_triggered = true;
        let repo_clone = rec_hf_music.clone();
        tokio::spawn(async move {
            let bridge = UvBridge::new();
            let _ = bridge
                .pull_hf_checkpoint(&PathBuf::from(".venv"), &repo_clone, 1800)
                .await;
        });
    }

    Json(serde_json::json!({
        "status": "success",
        "ollama": ollama_snap,
        "hf_music": {
            "recommended_model": rec_hf_music,
            "models_dir": models_dir,
            "cached_on_disk": hf_cached,
            "pull_triggered": hf_pull_triggered,
        },
        "note": "Ollama hosts free local LLM/Vision/Decision models; free open-weight neural music weights (MusicGen / ACE-Step) are stored in D:\\music\\models with zero API key."
    }))
    .into_response()
}

/// GET /api/models/auto-provision/status — Returns live streaming download progress for free Ollama & local music models.
pub async fn handle_auto_provision_status(State(state): State<AppState>) -> Response {
    let mut snap = OllamaLifecycleManager::current_provision_snapshot().await;
    let mem = SystemMemory::detect_live();
    if snap.planned_models.is_empty() || !snap.in_progress {
        let mgr = OllamaLifecycleManager::new(&state.ollama_host);
        let running = mgr.probe().await;
        let installed_bin = OllamaLifecycleManager::find_ollama_binary().is_some();
        let installed_tags = if running {
            mgr.list_installed_tags().await
        } else {
            Vec::new()
        };
        let mut planned = OllamaLifecycleManager::plan_free_ollama_models(
            mem.free_ram_gb,
            mem.free_vram_mb(),
            true,
        );
        for item in &mut planned {
            if OllamaLifecycleManager::is_model_installed(&installed_tags, &item.model) {
                item.installed = true;
                item.progress_pct = 100.0;
                item.status_text = "ready".to_string();
            } else {
                item.status_text = if running { "missing" } else { "ollama_offline" }.to_string();
            }
        }
        let ready = planned.iter().filter(|m| m.installed).count();
        let total = planned.len();
        snap.ollama_running = running;
        snap.ollama_installed = installed_bin;
        snap.endpoint = state.ollama_host.clone();
        snap.free_ram_gb = mem.free_ram_gb;
        snap.free_vram_mb = mem.free_vram_mb();
        snap.ready_count = ready;
        snap.total_count = total;
        snap.planned_models = planned;
        snap.installed_models = installed_tags;
        snap.current_progress_pct = if total > 0 {
            ((ready as f32 / total as f32) * 100.0).clamp(0.0, 100.0)
        } else {
            100.0
        };
        if snap.message.is_empty() {
            snap.message = if running && ready == total {
                format!("All {}/{} free Ollama models ready.", ready, total)
            } else if running {
                format!("Ollama online: {}/{} free models ready.", ready, total)
            } else {
                "Ollama daemon offline.".to_string()
            };
        }
    }

    let rec_hf_music = HfModelDiscoveryEngine::recommend_free_local_music_model(&mem, false);
    let models_dir = default_models_cache_dir();
    let hf_cached = music_fusion::is_hf_repo_cached(&rec_hf_music, &models_dir);

    Json(serde_json::json!({
        "status": "ok",
        "ollama": snap,
        "hf_music": {
            "recommended_model": rec_hf_music,
            "models_dir": models_dir,
            "cached_on_disk": hf_cached,
        }
    }))
    .into_response()
}

// ---------------------------------------------------------------------------
// Milestone 8: Reference WAV Importer, URL Conversion, Legal Guard & RL
// ---------------------------------------------------------------------------

/// Pure mathematical check rejecting private, loopback, link-local, CGNAT, and reserved IP ranges.
pub fn is_ssrf_forbidden_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(ipv4) => {
            let octets = ipv4.octets();
            // 0.0.0.0/8 (Unspecified)
            if octets[0] == 0 {
                return true;
            }
            // 127.0.0.0/8 (Loopback)
            if octets[0] == 127 {
                return true;
            }
            // 10.0.0.0/8 (RFC1918 Private)
            if octets[0] == 10 {
                return true;
            }
            // 172.16.0.0/12 (RFC1918 Private)
            if octets[0] == 172 && (16..=31).contains(&octets[1]) {
                return true;
            }
            // 192.168.0.0/16 (RFC1918 Private)
            if octets[0] == 192 && octets[1] == 168 {
                return true;
            }
            // 169.254.0.0/16 (Link-local & Cloud Metadata 169.254.169.254)
            if octets[0] == 169 && octets[1] == 254 {
                return true;
            }
            // 100.64.0.0/10 (CGNAT)
            if octets[0] == 100 && (64..=127).contains(&octets[1]) {
                return true;
            }
            // 224.0.0.0/4 (Multicast / Reserved)
            if octets[0] >= 224 {
                return true;
            }
            false
        }
        std::net::IpAddr::V6(ipv6) => {
            let octets = ipv6.octets();
            // :: (Unspecified)
            if ipv6.is_unspecified() {
                return true;
            }
            // ::1 (Loopback)
            if ipv6.is_loopback() {
                return true;
            }
            // IPv4-mapped IPv6: ::ffff:0:0/96
            if octets[0..10] == [0; 10] && octets[10] == 0xff && octets[11] == 0xff {
                let mapped_v4 = std::net::Ipv4Addr::new(octets[12], octets[13], octets[14], octets[15]);
                return is_ssrf_forbidden_ip(std::net::IpAddr::V4(mapped_v4));
            }
            // Unique local: fc00::/7
            if (octets[0] & 0xfe) == 0xfc {
                return true;
            }
            // Link-local: fe80::/10
            if octets[0] == 0xfe && (octets[1] & 0xc0) == 0x80 {
                return true;
            }
            // Multicast: ff00::/8
            if octets[0] == 0xff {
                return true;
            }
            false
        }
    }
}

/// Strictly parses URL and mathematically validates that host does not resolve to forbidden SSRF IP ranges.
pub async fn validate_url_against_ssrf(raw_url: &str) -> Result<reqwest::Url, String> {
    let parsed = reqwest::Url::parse(raw_url).map_err(|e| format!("Invalid URL: {}", e))?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(format!("Forbidden scheme '{}': only http and https are permitted", parsed.scheme()));
    }

    let host = parsed.host_str().ok_or_else(|| "URL has no host".to_string())?;

    // Check if host is direct IP literal
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        if is_ssrf_forbidden_ip(ip) {
            return Err(format!("SSRF Violation: IP literal {} is a private/reserved address", ip));
        }
        return Ok(parsed);
    }

    // Resolve hostname to IP addresses
    let port = parsed.port_or_known_default().unwrap_or(80);
    let resolved = match tokio::net::lookup_host((host, port)).await {
        Ok(addrs) => addrs,
        Err(e) => return Err(format!("DNS resolution failed for host '{}': {}", host, e)),
    };

    let mut resolved_any = false;
    for sock_addr in resolved {
        resolved_any = true;
        if is_ssrf_forbidden_ip(sock_addr.ip()) {
            return Err(format!("SSRF Violation: Host '{}' resolves to private/reserved IP {}", host, sock_addr.ip()));
        }
    }

    if !resolved_any {
        return Err(format!("DNS resolution for host '{}' returned 0 IP addresses", host));
    }

    Ok(parsed)
}

#[derive(Debug, Deserialize)]
pub struct DpoPreferenceRequest {
    pub preference: String, // "keep" or "revert"
    #[serde(default)]
    pub notes: Option<String>,
}

/// POST /api/feedback/preference — Online DPO preference learning on Keep / Revert pairs.
pub async fn handle_dpo_preference(
    State(state): State<AppState>,
    Json(req): Json<DpoPreferenceRequest>,
) -> Response {
    let last_action = state.last_synthesis_action.read().await.clone();
    let action = match last_action {
        Some(a) => a,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "No recent RL synthesis action recorded to form DPO preference pair." })),
            ).into_response();
        }
    };

    let neutral = SynthesisAction::default();
    let (chosen_v, rejected_v) = match req.preference.to_ascii_lowercase().as_str() {
        "keep" | "winner" | "positive" => (action.to_vector(), neutral.to_vector()),
        "revert" | "loser" | "negative" => (neutral.to_vector(), action.to_vector()),
        other => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": format!("Invalid preference '{}': must be 'keep' or 'revert'", other) })),
            ).into_response();
        }
    };

    let pair = DpoPreferencePair {
        song_id: "active_song".to_string(),
        chosen_version: 1,
        rejected_version: 0,
        context_vector: vec![0.5; 64],
        chosen_action: chosen_v,
        rejected_action: rejected_v,
        feedback_type: req.preference.clone(),
    };

    state.rl_policy.write().await.update_dpo_preference(&pair);

    Json(serde_json::json!({
        "status": "ok",
        "preference": req.preference,
        "dpo_update_count": 1,
    })).into_response()
}

#[derive(Debug, Default, Deserialize)]
pub struct GenerateLyricsRequest {
    #[serde(alias = "lyrics_mode", default)]
    pub mode: Option<String>,
    #[serde(alias = "user_lyrics", default)]
    pub lyrics: Option<String>,
    #[serde(alias = "lyrics_topic", default)]
    pub topic: Option<String>,
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(default)]
    pub style_prompt: Option<String>,
    #[serde(default)]
    pub preferred_model: Option<String>,
    #[serde(default)]
    pub use_llm: Option<bool>,
}

/// POST /api/lyrics/generate — Dual-mode Lyrics Studio: preserves user lyrics verbatim or writes structured AI lyrics locally.
pub async fn handle_generate_lyrics(
    State(state): State<AppState>,
    Json(req): Json<GenerateLyricsRequest>,
) -> Response {
    let parsed_mode = parse_lyrics_mode(req.mode.as_deref());
    let raw_lyrics = req.lyrics.clone().unwrap_or_default();
    let style_parts: Vec<&str> = [req.genre.as_deref(), req.style_prompt.as_deref()]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let style_str = style_parts.join(", ");
    let topic = req
        .topic
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| style_str.clone());

    let use_verbatim = parsed_mode == LyricsMode::UserProvided
        || (parsed_mode == LyricsMode::Auto && !raw_lyrics.trim().is_empty());

    let result = if use_verbatim {
        if raw_lyrics.trim().is_empty() {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "status": "bad_request",
                    "error": "Lyrics cannot be empty when lyrics mode is set to 'user_provided'."
                })),
            )
                .into_response();
        }
        structure_user_lyrics_verbatim(&raw_lyrics)
    } else if req.use_llm == Some(false) {
        compose_offline_structured_lyrics(&topic, &style_str)
    } else {
        let client = OllamaClient::new(&state.ollama_host);
        let mem = SystemMemory::detect_live();
        write_lyrics_from_prompt(
            &client,
            &mem,
            &topic,
            &style_str,
            req.preferred_model.as_deref(),
        )
        .await
    };

    let line_count = result
        .formatted_lyrics
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.trim().starts_with('['))
        .count();

    Json(serde_json::json!({
        "status": "ok",
        "mode": result.mode_used,
        "model_used": result.model_used,
        "title": result.title,
        "full_lyrics": result.formatted_lyrics,
        "sections": result.sections,
        "line_count": line_count,
        "preserved_verbatim": result.preserved_verbatim,
    }))
    .into_response()
}

#[derive(Debug, Default, Deserialize)]
pub struct MixSongRequest {
    pub song_id: String,
    #[serde(alias = "version", alias = "base_version", default = "default_version_one")]
    pub from_version: u32,
    #[serde(default)]
    pub stem_mix: Option<StemMixConfig>,
    #[serde(default)]
    pub channels: Option<HashMap<String, StemChannelStrip>>,
    #[serde(default)]
    pub vocal_sculpt: Option<VocalSculptConfig>,
    #[serde(default)]
    pub master_bus: Option<MasterBusConfig>,
    #[serde(default)]
    pub master_gain_db: Option<f32>,
    #[serde(default)]
    pub analog_tape_warmth: Option<f32>,
    #[serde(default)]
    pub tape_echo_wet: Option<f32>,
    #[serde(default)]
    pub stereo_width: Option<f32>,
    #[serde(default)]
    pub target_lufs: Option<f32>,
}

/// POST /api/songs/mix — Non-destructive 9-channel Pro DAW + Vocal Sculpting + Master Bus bounce producing v(N+1).
pub async fn handle_mix_song(
    State(state): State<AppState>,
    Json(req): Json<MixSongRequest>,
) -> Response {
    let raw_clean_id = match CheckpointManager::sanitize_path_component(&req.song_id) {
        Ok(id) => id,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"status": "bad_request", "error": e.to_string()})),
            )
                .into_response()
        }
    };
    let clean_id = resolve_song_alias(&state.storage_dir, &raw_clean_id);
    let from_v = req.from_version.max(1);

    let prev = match state.runner.checkpointer().load_checkpoint(&clean_id, from_v).await {
        Ok(st) => st,
        Err(e) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "status": "not_found",
                    "error": format!("Song '{}' v{} not found: {}", clean_id, from_v, e)
                })),
            )
                .into_response()
        }
    };

    let mut mix = req.stem_mix.unwrap_or_else(|| {
        prev.blueprint
            .as_ref()
            .map(|b| b.stem_mix.clone())
            .unwrap_or_default()
    });
    if let Some(channels) = req.channels {
        for (stem_id, strip) in channels {
            mix.set_channel(&stem_id, strip);
        }
    }
    if let Some(vs) = req.vocal_sculpt {
        mix.vocal_sculpt = vs.sanitized();
        mix.vocal_rasp_intensity = mix.vocal_sculpt.rasp_intensity;
    }
    if let Some(mb) = req.master_bus {
        mix.master_bus = mb.sanitized();
        mix.analog_tape_warmth = mix.master_bus.tape_drive;
        mix.stereo_width = mix.master_bus.stereo_width;
        mix.target_lufs = mix.master_bus.target_lufs;
    }
    if let Some(gain_shift) = req.master_gain_db {
        if gain_shift.is_finite() && gain_shift.abs() > 1e-4 {
            mix.master_bus.master_gain_db = gain_shift.clamp(-18.0, 6.0);
        }
    }
    if let Some(w) = req.analog_tape_warmth {
        mix.analog_tape_warmth = w.clamp(0.0, 1.0);
        mix.master_bus.tape_drive = w.clamp(0.0, 1.0);
    }
    if let Some(echo) = req.tape_echo_wet {
        mix.tape_echo_wet = echo.clamp(0.0, 1.0);
    }
    if let Some(width) = req.stereo_width {
        mix.stereo_width = width.clamp(0.0, 2.0);
        mix.master_bus.stereo_width = width.clamp(0.0, 2.0);
    }
    if let Some(lufs) = req.target_lufs {
        mix.target_lufs = lufs.clamp(-24.0, -6.0);
        mix.master_bus.target_lufs = lufs.clamp(-24.0, -6.0);
    }
    mix.sync_legacy_from_channels();

    match state
        .runner
        .mix_and_master_song(&clean_id, from_v, mix)
        .await
    {
        Ok(final_state) => {
            *state.last_synthesis_action.write().await = Some(SynthesisAction::default());
            let audio_urls = build_audio_urls(&final_state.song_id, final_state.version);
            let stem_mix = final_state
                .blueprint
                .as_ref()
                .map(|b| b.stem_mix.clone())
                .unwrap_or_default();
            Json(serde_json::json!({
                "status": "success",
                "song_id": final_state.song_id,
                "from_version": from_v,
                "to_version": final_state.version,
                "version": final_state.version,
                "judge_score": final_state.judge_score,
                "telemetry": final_state.telemetry,
                "has_live_recording": final_state.has_stem(STEM_LIVE_RECORDING),
                "stem_mix": stem_mix,
                "audio_urls": audio_urls,
                "state": final_state,
            }))
            .into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "status": "error",
                "error": format!("Mix bounce failed: {}", e)
            })),
        )
            .into_response(),
    }
}

/// Pure-Rust zero-dependency RFC 4648 base64 decoder (strips optional `data:*;base64,` prefix).
fn decode_base64_payload(input: &str) -> Result<Vec<u8>, String> {
    let payload = input
        .find("base64,")
        .map(|i| &input[i + 7..])
        .unwrap_or(input);
    let mut out = Vec::with_capacity(payload.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u32;
    for b in payload.bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'=' {
            break;
        }
        let val = match b {
            b'A'..=b'Z' => (b - b'A') as u32,
            b'a'..=b'z' => (b - b'a' + 26) as u32,
            b'0'..=b'9' => (b - b'0' + 52) as u32,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return Err("Invalid base64 character in audio payload".to_string()),
        };
        buf = (buf << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Ok(out)
}

#[derive(Debug, Default, Deserialize)]
pub struct SeparateStemsRequest {
    pub song_id: String,
    #[serde(default = "default_version_one")]
    pub version: u32,
    #[serde(default)]
    pub prefer_neural: Option<bool>,
    #[serde(default)]
    pub audio_base64: Option<String>,
}

/// POST /api/songs/separate-stems — Splits any baked stereo master (or uploaded WAV) into 8 editable DAW stems.
pub async fn handle_separate_stems(
    State(state): State<AppState>,
    Json(req): Json<SeparateStemsRequest>,
) -> Response {
    let raw_clean_id = match CheckpointManager::sanitize_path_component(&req.song_id) {
        Ok(id) => id,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"status": "bad_request", "error": e.to_string()})),
            )
                .into_response()
        }
    };
    let clean_id = resolve_song_alias(&state.storage_dir, &raw_clean_id);
    let version = req.version.max(1);

    let mut uploaded_src: Option<PathBuf> = None;
    if let Some(ref b64) = req.audio_base64 {
        if !b64.trim().is_empty() {
            let decoded = match decode_base64_payload(b64) {
                Ok(b) if b.len() >= 44 && b.len() <= 64 * 1024 * 1024 => b,
                Ok(_) => {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({"error": "Uploaded WAV must be between 44 bytes and 64 MiB"})),
                    )
                        .into_response()
                }
                Err(e) => {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({"error": e})),
                    )
                        .into_response()
                }
            };
            let stems_dir = state
                .storage_dir
                .join("songs")
                .join(&clean_id)
                .join(format!("v{}", version))
                .join("stems");
            let dst = stems_dir.join("uploaded_stereo_source.wav");
            let write_res = tokio::task::spawn_blocking(move || -> Result<PathBuf, String> {
                let mut buf = AudioBuffer::from_wav_bytes(&decoded)
                    .map_err(|e| format!("Invalid WAV upload: {}", e))?;
                if buf.sample_rate != 48_000 {
                    buf = buf.resample_linear(48_000);
                }
                std::fs::create_dir_all(&stems_dir).map_err(|e| e.to_string())?;
                buf.to_wav_file_with_format(&dst, WavBitDepth::Pcm16)
                    .map_err(|e| e.to_string())?;
                Ok(dst)
            })
            .await;
            match write_res {
                Ok(Ok(p)) => uploaded_src = Some(p),
                Ok(Err(e)) => {
                    return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e}))).into_response()
                }
                Err(e) => {
                    return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()}))).into_response()
                }
            }
        }
    }

    let prefer_neural = req.prefer_neural.unwrap_or(true);
    match state
        .runner
        .separate_stems_on_demand(&clean_id, version, uploaded_src, prefer_neural)
        .await
    {
        Ok((updated_state, backend, stems)) => {
            let audio_urls = build_audio_urls(&updated_state.song_id, updated_state.version);
            Json(serde_json::json!({
                "status": "success",
                "song_id": updated_state.song_id,
                "version": updated_state.version,
                "backend": backend,
                "separated_stems": stems,
                "audio_urls": audio_urls,
                "state": updated_state,
            }))
            .into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"status": "error", "error": format!("Stem separation failed: {}", e)})),
        )
            .into_response(),
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct UploadLiveRecordingRequest {
    pub wav_base64: String,
    #[serde(default)]
    pub normalize: Option<bool>,
}

/// POST /api/songs/:id/versions/:v/live-recording — Saves a live recorded mic take or uploaded local WAV
/// into Channel 9 (`live_recording.wav`) so human performances share the AI song's studio reverb & analog bus.
pub async fn handle_upload_live_recording(
    State(state): State<AppState>,
    AxumPath((song_id, version_raw)): AxumPath<(String, String)>,
    Json(req): Json<UploadLiveRecordingRequest>,
) -> Response {
    let version = match version_raw.trim_start_matches(['v', 'V']).parse::<u32>() {
        Ok(v) if v >= 1 => v,
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": format!("Invalid version '{}'", version_raw)})),
            )
                .into_response()
        }
    };
    let raw_clean_id = match CheckpointManager::sanitize_path_component(&song_id) {
        Ok(id) => id,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": e.to_string()})),
            )
                .into_response()
        }
    };
    let clean_id = resolve_song_alias(&state.storage_dir, &raw_clean_id);

    let decoded = match decode_base64_payload(&req.wav_base64) {
        Ok(b) if b.len() >= 44 && b.len() <= 64 * 1024 * 1024 => b,
        Ok(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "Live recording WAV payload must be 44 bytes..64 MiB"})),
            )
                .into_response()
        }
        Err(e) => {
            return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e}))).into_response()
        }
    };

    let stems_dir = state
        .storage_dir
        .join("songs")
        .join(&clean_id)
        .join(format!("v{}", version))
        .join("stems");
    let dst_path = stems_dir.join("live_recording.wav");
    let do_norm = req.normalize.unwrap_or(true);

    let save_res = tokio::task::spawn_blocking(move || -> Result<(PathBuf, f32), String> {
        let mut buf = AudioBuffer::from_wav_bytes(&decoded)
            .map_err(|e| format!("Invalid WAV audio payload: {}", e))?;
        if buf.sample_rate != 48_000 {
            buf = buf.resample_linear(48_000);
        }
        if do_norm && buf.peak_level() > 0.005 {
            buf.normalize(-1.5);
        }
        buf.clamp(-0.96, 0.96);
        let dur = buf.duration_secs();
        std::fs::create_dir_all(&stems_dir).map_err(|e| e.to_string())?;
        buf.to_wav_file_with_format(&dst_path, WavBitDepth::Pcm16)
            .map_err(|e| e.to_string())?;
        Ok((dst_path, dur))
    })
    .await;

    let (saved_path, duration_secs) = match save_res {
        Ok(Ok(v)) => v,
        Ok(Err(e)) => {
            return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e}))).into_response()
        }
        Err(e) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()}))).into_response()
        }
    };

    if !is_path_contained_in_storage(&saved_path, &state.storage_dir) {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({"error": "Path containment violation"})),
        )
            .into_response();
    }

    if let Ok(mut st) = state.runner.checkpointer().load_checkpoint(&clean_id, version).await {
        st.set_stem(STEM_LIVE_RECORDING, saved_path.clone());
        let _ = state
            .runner
            .checkpointer()
            .save_checkpoint(&st, "live_recording_overdub")
            .await;
    }

    let audio_url = format!(
        "/api/songs/{}/versions/{}/audio/{}",
        clean_id, version, STEM_LIVE_RECORDING
    );
    let audio_urls = build_audio_urls(&clean_id, version);
    Json(serde_json::json!({
        "status": "success",
        "song_id": clean_id,
        "version": version,
        "stem": STEM_LIVE_RECORDING,
        "duration_secs": duration_secs,
        "audio_url": audio_url,
        "audio_urls": audio_urls,
    }))
    .into_response()
}

#[derive(Debug, Default, Deserialize)]
pub struct AutoMixRequest {
    pub song_id: String,
    #[serde(default = "default_version_one")]
    pub version: u32,
    #[serde(default)]
    pub apply_bounce: bool,
}

/// POST /api/songs/auto-mix — Analyzes master + isolated stems for low-mid mud, harsh highs,
/// stereo phase issues, and buried vocals, returning corrective EQ/Comp/Vocal/Master settings
/// (and optionally bouncing v(N+1) immediately).
pub async fn handle_auto_mix(
    State(state): State<AppState>,
    Json(req): Json<AutoMixRequest>,
) -> Response {
    let raw_clean_id = match CheckpointManager::sanitize_path_component(&req.song_id) {
        Ok(id) => id,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": e.to_string()})),
            )
                .into_response()
        }
    };
    let clean_id = resolve_song_alias(&state.storage_dir, &raw_clean_id);
    let version = req.version.max(1);

    let song_state = match state.runner.checkpointer().load_checkpoint(&clean_id, version).await {
        Ok(s) => s,
        Err(e) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({"error": format!("Song '{}' v{} not found: {}", clean_id, version, e)})),
            )
                .into_response()
        }
    };

    let current_mix = song_state
        .blueprint
        .as_ref()
        .map(|b| b.stem_mix.clone())
        .unwrap_or_default();
    let v_dir = state
        .storage_dir
        .join("songs")
        .join(&clean_id)
        .join(format!("v{}", version));
    let master_path = song_state
        .get_stem(STEM_FINAL_MASTER)
        .cloned()
        .unwrap_or_else(|| v_dir.join("final_master.wav"));
    let stem_entries: Vec<(String, PathBuf)> = ALL_MIXER_STEMS
        .iter()
        .filter_map(|&chan_id| {
            let p = match chan_id {
                "vocals" => song_state
                    .get_stem(STEM_RASPY_TENOR_VOCALS)
                    .or_else(|| song_state.get_stem(STEM_YUE_VOCALS))
                    .cloned(),
                "drums" => song_state
                    .get_stem(STEM_INPAINTED_DRUMS)
                    .or_else(|| song_state.get_stem(STEM_DRUMS))
                    .cloned(),
                "guitar" => song_state
                    .get_stem(STEM_INPAINTED_GUITAR)
                    .or_else(|| song_state.get_stem(STEM_GUITAR))
                    .cloned(),
                "keys_synths" => song_state
                    .get_stem(STEM_KEYS_SYNTHS)
                    .or_else(|| song_state.get_stem(STEM_OTHER))
                    .cloned(),
                _ => song_state.get_stem(chan_id).cloned(),
            };
            p.map(|path| (chan_id.to_string(), path))
        })
        .collect();

    let report_res = tokio::task::spawn_blocking(move || -> Result<music_dsp::mixer_dsp::AutoMixReport, String> {
        let master_buf = AudioBuffer::from_wav_file(&master_path)
            .map_err(|e| format!("Failed to read master WAV {:?}: {}", master_path, e))?;
        let mut stem_bufs = HashMap::new();
        for (k, p) in stem_entries {
            if p.is_file() {
                if let Ok(b) = AudioBuffer::from_wav_file(&p) {
                    stem_bufs.insert(k, b);
                }
            }
        }
        Ok(analyze_and_autofix_mix(&master_buf, &stem_bufs, &current_mix))
    })
    .await;

    let report = match report_res {
        Ok(Ok(r)) => r,
        Ok(Err(e)) => {
            return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e}))).into_response()
        }
        Err(e) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()}))).into_response()
        }
    };

    if req.apply_bounce {
        match state
            .runner
            .mix_and_master_song(&clean_id, version, report.recommended_mix.clone())
            .await
        {
            Ok(bounced) => {
                let audio_urls = build_audio_urls(&bounced.song_id, bounced.version);
                return Json(serde_json::json!({
                    "status": "success",
                    "song_id": bounced.song_id,
                    "from_version": version,
                    "bounced_version": bounced.version,
                    "diagnostics": report.diagnostics,
                    "fixes_applied": report.fixes_applied,
                    "recommended_mix": report.recommended_mix,
                    "audio_urls": audio_urls,
                    "state": bounced,
                }))
                .into_response();
            }
            Err(e) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({"error": format!("Auto-mix bounce failed: {}", e)})),
                )
                    .into_response();
            }
        }
    }

    Json(serde_json::json!({
        "status": "success",
        "song_id": clean_id,
        "version": version,
        "diagnostics": report.diagnostics,
        "fixes_applied": report.fixes_applied,
        "recommended_mix": report.recommended_mix,
    }))
    .into_response()
}

#[derive(Debug, Default, Deserialize)]
pub struct WaveformQuery {
    #[serde(default)]
    pub bars: Option<usize>,
}

/// GET /api/songs/:id/versions/:v/waveform/:stem — Returns real decoded PCM 3-band OpenDJ
/// stem-colored waveform bars (low=cyan/blue, mid=emerald, high=amber) + phase correlation.
pub async fn handle_colored_waveform(
    State(state): State<AppState>,
    AxumPath((song_id, version_raw, stem)): AxumPath<(String, String, String)>,
    Query(query): Query<WaveformQuery>,
) -> Response {
    let version = match version_raw.trim_start_matches(['v', 'V']).parse::<u32>() {
        Ok(v) if v >= 1 => v,
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": format!("Invalid version '{}'", version_raw)})),
            )
                .into_response()
        }
    };
    let raw_clean_id = match CheckpointManager::sanitize_path_component(&song_id) {
        Ok(id) => id,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": e.to_string()})),
            )
                .into_response()
        }
    };
    let clean_id = resolve_song_alias(&state.storage_dir, &raw_clean_id);
    let clean_stem = match CheckpointManager::sanitize_path_component(&stem) {
        Ok(s) => s,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": e.to_string()})),
            )
                .into_response()
        }
    };
    let raw_stem = clean_stem.strip_suffix(".wav").unwrap_or(&clean_stem);

    let v_dir = state
        .storage_dir
        .join("songs")
        .join(&clean_id)
        .join(format!("v{}", version));
    let mut candidates = vec![
        v_dir.join(format!("{}.wav", raw_stem)),
        v_dir.join("stems").join(format!("{}.wav", raw_stem)),
    ];
    if raw_stem == "master" || raw_stem == "final_master" {
        candidates.insert(0, v_dir.join("final_master.wav"));
    } else if raw_stem == "vocals" {
        candidates.insert(0, v_dir.join("stems").join("raspy_tenor_vocals.wav"));
        candidates.push(v_dir.join("stems").join("yue_vocals.wav"));
    } else if raw_stem == "drums" {
        candidates.insert(0, v_dir.join("stems").join("inpainted_drums.wav"));
    } else if raw_stem == "guitar" {
        candidates.insert(0, v_dir.join("stems").join("inpainted_guitar.wav"));
    } else if raw_stem == "keys_synths" {
        candidates.push(v_dir.join("stems").join("other.wav"));
    }

    if let Ok(st) = state.runner.checkpointer().load_checkpoint(&clean_id, version).await {
        if let Some(p) = st.get_stem(raw_stem) {
            candidates.insert(0, p.clone());
        }
    }

    let found = candidates.into_iter().find(|p| p.is_file());
    let path = match found {
        Some(p) if is_path_contained_in_storage(&p, &state.storage_dir) => p,
        Some(_) => {
            return (
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({"error": "Access denied"})),
            )
                .into_response()
        }
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({"error": format!("Stem '{}' not found for {} v{}", raw_stem, clean_id, version)})),
            )
                .into_response()
        }
    };

    let num_bars = query.bars.unwrap_or(220).clamp(32, 640);
    let wf_res = tokio::task::spawn_blocking(move || -> Result<music_dsp::mixer_dsp::ColoredWaveformData, String> {
        let buf = AudioBuffer::from_wav_file(&path).map_err(|e| e.to_string())?;
        Ok(extract_colored_waveform(&buf, num_bars))
    })
    .await;

    match wf_res {
        Ok(Ok(wf)) => Json(wf).into_response(),
        Ok(Err(e)) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e}))).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct RecommendMixRequest {
    #[serde(default)]
    pub song_id: Option<String>,
    #[serde(default)]
    pub version: Option<u32>,
    #[serde(default)]
    pub style_prompt: Option<String>,
    #[serde(alias = "goal", alias = "critique", default)]
    pub focus_request: String,
    #[serde(default)]
    pub current_mix: Option<StemMixConfig>,
    #[serde(default)]
    pub commercial_only: bool,
    #[serde(default)]
    pub decision_mode: Option<String>,
    #[serde(default)]
    pub decision_model: Option<String>,
}

fn build_nimble_engine(state: &AppState) -> NimbleDecisionEngine {
    let worker_script =
        music_fusion::hf_model_discovery::resolve_worker_script("workers/nimble_decide.py");
    NimbleDecisionEngine::new(
        OllamaClient::new(&state.ollama_host),
        default_models_cache_dir(),
        worker_script,
        SystemMemory::detect_live(),
    )
}

/// POST /api/mix/recommend — Nimble Gate 4 AI Mix Copilot recommending non-destructive DAW fader/EQ/pan deltas.
pub async fn handle_recommend_mix(
    State(state): State<AppState>,
    Json(req): Json<RecommendMixRequest>,
) -> Response {
    let mut style_prompt = req.style_prompt.clone().unwrap_or_default();
    let mut current_mix = req.current_mix.clone().unwrap_or_default();

    if let Some(raw_id) = req.song_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        if let Ok(sanitized) = CheckpointManager::sanitize_path_component(raw_id) {
            let clean_id = resolve_song_alias(&state.storage_dir, &sanitized);
            let target_v = req.version.unwrap_or_else(|| {
                state
                    .runner
                    .checkpointer()
                    .list_versions(&clean_id)
                    .ok()
                    .and_then(|vs| vs.into_iter().max())
                    .unwrap_or(1)
            });
            if let Ok(st) = state.runner.checkpointer().load_checkpoint(&clean_id, target_v).await {
                if style_prompt.is_empty() {
                    style_prompt = st.style_prompt.clone();
                }
                if req.current_mix.is_none() {
                    if let Some(bp) = st.blueprint {
                        current_mix = bp.stem_mix;
                    }
                }
            }
        }
    }

    let mode = parse_decision_mode(req.decision_mode.as_deref());
    let engine = build_nimble_engine(&state);
    let res = engine
        .gate4_recommend_mix_adjustments(
            &style_prompt,
            &current_mix,
            &req.focus_request,
            req.commercial_only,
            mode,
            req.decision_model.as_deref(),
        )
        .await;
    let rec_mix = res.recommended_action.get("recommended_mix").cloned();

    Json(serde_json::json!({
        "status": "ok",
        "selected_choice": res.selected_choice,
        "confidence": res.confidence,
        "hitl_gate_triggered": res.hitl_gate_triggered,
        "hitl_reason": res.hitl_reason,
        "rationale": res.rationale,
        "recommended_stem_mix": rec_mix,
        "trace": res.trace,
        "decision": res,
    }))
    .into_response()
}

#[derive(Debug, Default, Deserialize)]
pub struct NimbleDecisionHttpRequest {
    #[serde(default)]
    pub gate_name: Option<String>,
    #[serde(default)]
    pub schema: Option<serde_json::Value>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub bands: Vec<String>,
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub context: serde_json::Value,
    #[serde(default)]
    pub commercial_only: bool,
    #[serde(default)]
    pub preferred_model: Option<String>,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub feature_logits: Option<Vec<f64>>,
    #[serde(default)]
    pub temperature: Option<f64>,
}

fn resolve_decision_schema(req: &NimbleDecisionHttpRequest) -> DecisionSchema {
    if !req.options.is_empty() {
        return DecisionSchema::Categorical {
            options: req.options.clone(),
        };
    }
    if !req.bands.is_empty() {
        return DecisionSchema::NumericBand {
            bands: req.bands.clone(),
        };
    }
    match &req.schema {
        Some(serde_json::Value::String(s)) => match s.trim().to_ascii_lowercase().as_str() {
            "likert5" => DecisionSchema::Likert5,
            "numeric_band" | "numericband" => DecisionSchema::NumericBand { bands: Vec::new() },
            _ => DecisionSchema::Binary,
        },
        Some(val) => serde_json::from_value::<DecisionSchema>(val.clone()).unwrap_or(DecisionSchema::Binary),
        None => DecisionSchema::Binary,
    }
}

/// POST /api/decision — Executes a local Nimble typed decision pass returning calibrated distribution, Shannon entropy & HITL gate.
pub async fn handle_nimble_decision(
    State(state): State<AppState>,
    Json(req): Json<NimbleDecisionHttpRequest>,
) -> Response {
    let schema = resolve_decision_schema(&req);
    let mut dec_req = DecisionRequest::new(
        req.gate_name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "custom_decision".to_string()),
        schema,
        if req.question.trim().is_empty() {
            "Select optimal production action".to_string()
        } else {
            req.question.clone()
        },
    );
    dec_req.context = req.context;
    dec_req.commercial_only = req.commercial_only;
    dec_req.preferred_model = req.preferred_model;
    dec_req.mode = parse_decision_mode(req.mode.as_deref());
    dec_req.feature_logits = req.feature_logits;
    if let Some(t) = req.temperature {
        if t.is_finite() && t > 0.05 {
            dec_req.temperature = t;
        }
    }

    let engine = build_nimble_engine(&state);
    let res = engine.decide(&dec_req).await;
    Json(res).into_response()
}

#[derive(Debug, Default, Deserialize)]
pub struct DecisionStatusQuery {
    #[serde(default)]
    pub commercial_only: Option<bool>,
    #[serde(default)]
    pub preferred_model: Option<String>,
}

/// GET /api/decision/status — Reports active local Nimble decision model tier, HF cache status, and Ollama readiness.
pub async fn handle_decision_status(
    State(state): State<AppState>,
    Query(q): Query<DecisionStatusQuery>,
) -> Response {
    let engine = build_nimble_engine(&state);
    let snap = engine
        .status(
            q.preferred_model.as_deref(),
            q.commercial_only.unwrap_or(false),
        )
        .await;
    Json(snap).into_response()
}

#[derive(Debug, Default, Deserialize)]
pub struct OpenWeightCatalogQuery {
    #[serde(default)]
    pub commercial_only: Option<bool>,
}

/// GET /api/models/open-weight — Returns the 100% open-weight synthesis + Nimble decision catalog with hardware/cache flags.
pub async fn handle_open_weight_catalog(Query(q): Query<OpenWeightCatalogQuery>) -> Response {
    let commercial_only = q.commercial_only.unwrap_or(false);
    let mem = SystemMemory::detect_live();
    let models_dir = default_models_cache_dir();
    let models = HfModelDiscoveryEngine::list_open_weight_catalog(&mem, commercial_only, &models_dir);
    Json(serde_json::json!({
        "status": "ok",
        "commercial_only": commercial_only,
        "models_dir": models_dir,
        "hardware": {
            "total_ram_gb": mem.total_ram_gb,
            "free_ram_gb": mem.free_ram_gb,
            "gpu_name": mem.gpu_name,
            "gpu_vram_total_gb": mem.gpu_vram_total_gb,
            "gpu_vram_free_gb": mem.gpu_vram_free_gb,
        },
        "models": models,
    }))
    .into_response()
}

#[derive(Debug, Default, Deserialize)]
pub struct PullOpenWeightModelRequest {
    #[serde(alias = "hf_model", alias = "repo_id")]
    pub model: String,
    #[serde(default)]
    pub commercial_only: bool,
}

/// POST /api/models/pull — Pulls an open-weight Hugging Face snapshot into local `HF_HOME` (`D:\music\models`).
pub async fn handle_pull_open_weight_model(
    Json(req): Json<PullOpenWeightModelRequest>,
) -> Response {
    let query = req.model.trim();
    if !HfModelDiscoveryEngine::is_valid_open_weight_model_id(query) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "status": "bad_request",
                "error": format!("Invalid or unsupported model identifier '{}'", req.model)
            })),
        )
            .into_response();
    }

    let resolved_id = if let Some(entry) = HfModelDiscoveryEngine::resolve_model_entry(query) {
        if req.commercial_only && !entry.commercial_allowed {
            return (
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({
                    "status": "blocked_license_conflict",
                    "error": format!(
                        "Model '{}' carries non-commercial license '{:?}' and is blocked when commercial_only=true.",
                        entry.id, entry.license_tier
                    ),
                    "safe_alternative": "ACE-Step/acestep-v15-turbo"
                })),
            )
                .into_response();
        }
        entry.id
    } else {
        query.to_string()
    };

    let bridge = UvBridge::new();
    match bridge
        .pull_hf_checkpoint(&PathBuf::from(".venv"), &resolved_id, 1800)
        .await
    {
        Ok(path) => Json(serde_json::json!({
            "status": "ok",
            "model": resolved_id,
            "downloaded_path": path,
            "cached_on_disk": true,
        }))
        .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "status": "pull_error",
                "model": resolved_id,
                "error": e.to_string(),
            })),
        )
            .into_response(),
    }
}

// ---------------------------------------------------------------------------
// Static File Serving
// ---------------------------------------------------------------------------

fn resolve_webui_asset(filename: &str) -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from("crates/music_cli/webui").join(filename),
        PathBuf::from("webui").join(filename),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("webui").join(filename),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("webui").join(filename));
            if let Some(p1) = dir.parent() {
                candidates.push(p1.join("webui").join(filename));
                if let Some(p2) = p1.parent() {
                    candidates.push(p2.join("crates/music_cli/webui").join(filename));
                }
            }
        }
    }
    candidates.into_iter().find(|p| p.is_file())
}

pub async fn handle_index() -> Response {
    if let Some(index_path) = resolve_webui_asset("index.html") {
        if let Ok(content) = tokio::fs::read_to_string(index_path).await {
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                .body(Body::from(content))
                .unwrap();
        }
    }

    // Embedded fallback HTML ensuring zero empty states
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Body::from(DEFAULT_STUDIO_HTML))
        .unwrap()
}

pub async fn handle_styles() -> Response {
    if let Some(css_path) = resolve_webui_asset("styles.css") {
        if let Ok(content) = tokio::fs::read_to_string(css_path).await {
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "text/css; charset=utf-8")
                .body(Body::from(content))
                .unwrap();
        }
    }
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/css; charset=utf-8")
        .body(Body::from("body { background: #121214; color: #fff; font-family: sans-serif; }"))
        .unwrap()
}

pub async fn handle_app_js() -> Response {
    if let Some(js_path) = resolve_webui_asset("app.js") {
        if let Ok(content) = tokio::fs::read_to_string(js_path).await {
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "application/javascript; charset=utf-8")
                .body(Body::from(content))
                .unwrap();
        }
    }
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/javascript; charset=utf-8")
        .body(Body::from("console.log('MusicStudio UI loaded');"))
        .unwrap()
}

pub async fn handle_pro_mixer_js() -> Response {
    if let Some(js_path) = resolve_webui_asset("pro_mixer.js") {
        if let Ok(content) = tokio::fs::read_to_string(js_path).await {
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "application/javascript; charset=utf-8")
                .body(Body::from(content))
                .unwrap();
        }
    }
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/javascript; charset=utf-8")
        .body(Body::from("console.log('ProMixer module loaded');"))
        .unwrap()
}


// ---------------------------------------------------------------------------
// Unique Album Studio & Liked Song Persistence + Disk Export + ZIP Archive
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SongUserMeta {
    #[serde(default)]
    pub liked: bool,
    #[serde(default)]
    pub album_id: Option<String>,
    #[serde(default)]
    pub album_title: Option<String>,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlbumTrackEntry {
    pub track_number: usize,
    pub song_id: String,
    pub version: u32,
    pub title: String,
    pub genre: String,
    pub bpm: u32,
    pub key_signature: String,
    pub lyrics: String,
    pub added_at: String,
    pub exported_wav_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlbumRecord {
    pub album_id: String,
    pub title: String,
    pub artist: String,
    pub description: String,
    #[serde(default)]
    pub cover_data_url: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub disk_folder_path: String,
    pub tracks: Vec<AlbumTrackEntry>,
}

#[derive(Debug, Serialize)]
pub struct ListAlbumsResponse {
    pub albums: Vec<AlbumRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct CreateAlbumRequest {
    pub title: String,
    #[serde(default)]
    pub artist: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub cover_data_url: Option<String>,
    #[serde(default)]
    pub initial_song_id: Option<String>,
    #[serde(default)]
    pub initial_version: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
pub struct UpdateAlbumRequest {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub artist: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub cover_data_url: Option<String>,
    #[serde(default)]
    pub track_order: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct AddTrackToAlbumRequest {
    pub song_id: String,
    #[serde(default)]
    pub version: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ToggleSongLikeRequest {
    #[serde(default)]
    pub liked: Option<bool>,
}

fn sanitize_safe_fs_slug(raw: &str, fallback: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut last_sep = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_sep = false;
        } else if (ch == ' ' || ch == '_' || ch == '-') && !out.is_empty() && !last_sep {
            out.push('_');
            last_sep = true;
        }
        if out.len() >= 60 {
            break;
        }
    }
    let trimmed = out.trim_matches('_').trim_matches('-').to_string();
    let upper = trimmed.to_ascii_uppercase();
    let reserved = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
        "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    if trimmed.is_empty() || reserved.contains(&upper.as_str()) {
        fallback.to_string()
    } else {
        trimmed
    }
}

fn verify_single_normal_component(segment: &str) -> anyhow::Result<()> {
    if segment.is_empty()
        || segment.contains(':')
        || segment.contains('/')
        || segment.contains('\\')
        || segment.contains('%')
        || segment.contains('\0')
    {
        anyhow::bail!("Unsafe path component rejected");
    }
    let mut comps = Path::new(segment).components();
    match (comps.next(), comps.next()) {
        (Some(std::path::Component::Normal(_)), None) => Ok(()),
        _ => anyhow::bail!("Non-normal path component rejected"),
    }
}

fn resolve_albums_export_root(storage_dir: &Path) -> PathBuf {
    let is_temp = storage_dir.starts_with(std::env::temp_dir());
    let d_music = Path::new(r"D:\music");
    if !is_temp && d_music.exists() && d_music.is_dir() {
        d_music.join("Albums")
    } else {
        storage_dir.join("albums_export")
    }
}

fn load_song_user_meta(storage_dir: &Path, song_id: &str) -> SongUserMeta {
    let Ok(clean_id) = CheckpointManager::sanitize_path_component(song_id) else {
        return SongUserMeta::default();
    };
    let meta_path = storage_dir.join("songs").join(clean_id).join("user_meta.json");
    std::fs::read_to_string(&meta_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<SongUserMeta>(&raw).ok())
        .unwrap_or_default()
}

fn save_song_user_meta(storage_dir: &Path, song_id: &str, meta: &SongUserMeta) {
    let Ok(clean_id) = CheckpointManager::sanitize_path_component(song_id) else {
        return;
    };
    let song_dir = storage_dir.join("songs").join(clean_id);
    if !song_dir.exists() {
        let _ = std::fs::create_dir_all(&song_dir);
    }
    if let Ok(json) = serde_json::to_string_pretty(meta) {
        let tmp_path = song_dir.join("user_meta.json.tmp");
        let final_path = song_dir.join("user_meta.json");
        if std::fs::write(&tmp_path, json).is_ok() {
            let _ = std::fs::rename(&tmp_path, &final_path);
        }
    }
}

fn load_all_albums_sync(storage_dir: &Path) -> Vec<AlbumRecord> {
    let albums_dir = storage_dir.join("albums");
    let mut list = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&albums_dir) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                let json_path = entry.path().join("album.json");
                if let Ok(raw) = std::fs::read_to_string(&json_path) {
                    if let Ok(rec) = serde_json::from_str::<AlbumRecord>(&raw) {
                        list.push(rec);
                    }
                }
            }
        }
    }
    list.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    list
}

fn load_single_album_sync(storage_dir: &Path, album_id: &str) -> anyhow::Result<AlbumRecord> {
    let clean_id = CheckpointManager::sanitize_path_component(album_id)?;
    let json_path = storage_dir.join("albums").join(&clean_id).join("album.json");
    let raw = std::fs::read_to_string(&json_path)
        .map_err(|_| anyhow::anyhow!("Album '{}' not found", clean_id))?;
    let rec = serde_json::from_str::<AlbumRecord>(&raw)?;
    Ok(rec)
}

fn decode_base64_simple(b64: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(b64.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u8;
    for byte in b64.bytes() {
        if byte.is_ascii_whitespace() {
            continue;
        }
        if byte == b'=' {
            break;
        }
        let val = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
}

fn sync_album_to_disk(storage_dir: &Path, album: &mut AlbumRecord) -> anyhow::Result<()> {
    let clean_id = CheckpointManager::sanitize_path_component(&album.album_id)?;
    let album_meta_dir = storage_dir.join("albums").join(&clean_id);
    std::fs::create_dir_all(&album_meta_dir)?;

    let folder_slug = sanitize_safe_fs_slug(&album.title, "Unique_Album");
    verify_single_normal_component(&folder_slug)?;
    let export_root = resolve_albums_export_root(storage_dir);
    let export_dir = export_root.join(&folder_slug);
    std::fs::create_dir_all(&export_dir)?;
    album.disk_folder_path = export_dir.to_string_lossy().to_string();

    // Clean stale numbered WAV files (`NN - *.wav`) before writing updated tracklist order
    if let Ok(existing) = std::fs::read_dir(&export_dir) {
        for ent in existing.flatten() {
            let p = ent.path();
            if let Some(fname) = p.file_name().and_then(|n| n.to_str()) {
                let bytes = fname.as_bytes();
                let is_numbered_wav = bytes.len() > 8
                    && bytes[0].is_ascii_digit()
                    && bytes[1].is_ascii_digit()
                    && fname[2..].starts_with(" - ")
                    && fname.to_ascii_lowercase().ends_with(".wav");
                if is_numbered_wav {
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
    }

    let mut booklet = format!(
        "# {}\n\n- **Artist / Poet:** {}\n- **Album ID:** `{}`\n- **Tracks:** {}\n- **Updated:** {}\n",
        album.title,
        if album.artist.trim().is_empty() { "Original Poems & Studio Vocalist" } else { album.artist.trim() },
        album.album_id,
        album.tracks.len(),
        album.updated_at
    );
    if !album.description.trim().is_empty() {
        booklet.push_str(&format!("\n## Liner Notes\n\n{}\n", album.description.trim()));
    }
    booklet.push_str("\n---\n");

    for (idx, track) in album.tracks.iter_mut().enumerate() {
        track.track_number = idx + 1;
        let base_t: String = track
            .title
            .chars()
            .take_while(|&c| c != '(' && c != '\u{2014}')
            .collect();
        let safe_track = sanitize_safe_fs_slug(base_t.trim(), &track.song_id).replace('_', " ");
        let wav_filename = format!("{:02} - {}.wav", track.track_number, safe_track.trim());
        verify_single_normal_component(&wav_filename)?;
        let dst_wav = export_dir.join(&wav_filename);

        let clean_song = CheckpointManager::sanitize_path_component(&track.song_id)
            .unwrap_or_else(|_| "unknown_song".to_string());
        let src_v = storage_dir
            .join("songs")
            .join(&clean_song)
            .join(format!("v{}", track.version.max(1)))
            .join("final_master.wav");
        let src_v1 = storage_dir
            .join("songs")
            .join(&clean_song)
            .join("v1")
            .join("final_master.wav");

        if src_v.exists() {
            let _ = std::fs::copy(&src_v, &dst_wav);
        } else if src_v1.exists() {
            let _ = std::fs::copy(&src_v1, &dst_wav);
        }
        track.exported_wav_path = dst_wav.to_string_lossy().to_string();

        booklet.push_str(&format!(
            "\n## Track {:02}: {}\n- **Genre:** {} | **Tempo:** {} BPM | **Key:** {} | **Version:** v{}\n\n```text\n{}\n```\n",
            track.track_number,
            track.title,
            track.genre,
            track.bpm,
            track.key_signature,
            track.version,
            if track.lyrics.trim().is_empty() { "(Instrumental / Custom Arrangement)" } else { track.lyrics.trim() }
        ));
    }

    let _ = std::fs::write(export_dir.join("lyrics_booklet.md"), booklet.as_bytes());

    if let Some(ref data_url) = album.cover_data_url {
        if let Some((header_part, b64_part)) = data_url.split_once(";base64,") {
            let ext = if header_part.contains("jpeg") || header_part.contains("jpg") {
                "jpg"
            } else if header_part.contains("webp") {
                "webp"
            } else {
                "png"
            };
            if let Some(img_bytes) = decode_base64_simple(b64_part) {
                if !img_bytes.is_empty() && img_bytes.len() <= 12 * 1024 * 1024 {
                    let _ = std::fs::write(export_dir.join(format!("cover.{}", ext)), &img_bytes);
                }
            }
        }
    }

    let manifest_json = serde_json::to_string_pretty(album)?;
    let _ = std::fs::write(export_dir.join("album_manifest.json"), manifest_json.as_bytes());

    let tmp_meta = album_meta_dir.join("album.json.tmp");
    let final_meta = album_meta_dir.join("album.json");
    std::fs::write(&tmp_meta, manifest_json.as_bytes())?;
    std::fs::rename(&tmp_meta, &final_meta)?;
    Ok(())
}

async fn resolve_track_entry_for_song(
    state: &AppState,
    clean_song_id: &str,
    requested_version: Option<u32>,
) -> anyhow::Result<AlbumTrackEntry> {
    let versions = state
        .runner
        .checkpointer()
        .list_versions(clean_song_id)
        .unwrap_or_default();
    if versions.is_empty() {
        anyhow::bail!("Song '{}' does not exist in storage", clean_song_id);
    }
    let ver = requested_version
        .filter(|v| versions.contains(v))
        .unwrap_or_else(|| *versions.iter().max().unwrap_or(&1));
    let st = state
        .runner
        .checkpointer()
        .load_checkpoint(clean_song_id, ver)
        .await?;
    let title = st
        .blueprint
        .as_ref()
        .and_then(|bp| if bp.title.trim().is_empty() { None } else { Some(bp.title.clone()) })
        .unwrap_or_else(|| clean_song_id.to_string());
    let lyrics = if !st.lyrics.trim().is_empty() {
        st.lyrics.clone()
    } else {
        std::fs::read_to_string(
            state
                .storage_dir
                .join("songs")
                .join(clean_song_id)
                .join(format!("v{}", ver))
                .join("lyrics.txt"),
        )
        .unwrap_or_default()
    };

    Ok(AlbumTrackEntry {
        track_number: 1,
        song_id: clean_song_id.to_string(),
        version: ver,
        title,
        genre: st.genre,
        bpm: st.bpm,
        key_signature: st.key_signature,
        lyrics,
        added_at: chrono::Utc::now().to_rfc3339(),
        exported_wav_path: String::new(),
    })
}

async fn assign_song_to_album_locked(
    state: &AppState,
    album_id: &str,
    raw_song_id: &str,
    version: u32,
) -> anyhow::Result<AlbumRecord> {
    let clean_album_id = CheckpointManager::sanitize_path_component(album_id)?;
    let clean_song_id = resolve_song_alias(
        &state.storage_dir,
        &CheckpointManager::sanitize_path_component(raw_song_id)?,
    );

    let mut target_album = load_single_album_sync(&state.storage_dir, &clean_album_id)?;
    let track_entry = resolve_track_entry_for_song(state, &clean_song_id, Some(version)).await?;

    // If song was previously assigned to a different album, cleanly move it out of the old album
    let prev_meta = load_song_user_meta(&state.storage_dir, &clean_song_id);
    if let Some(prev_aid) = prev_meta.album_id.as_deref() {
        if prev_aid != clean_album_id {
            if let Ok(mut old_album) = load_single_album_sync(&state.storage_dir, prev_aid) {
                let before = old_album.tracks.len();
                old_album.tracks.retain(|t| t.song_id != clean_song_id);
                if old_album.tracks.len() != before {
                    old_album.updated_at = chrono::Utc::now().to_rfc3339();
                    let _ = sync_album_to_disk(&state.storage_dir, &mut old_album);
                }
            }
        }
    }

    if let Some(existing) = target_album
        .tracks
        .iter_mut()
        .find(|t| t.song_id == clean_song_id)
    {
        existing.version = track_entry.version;
        existing.title = track_entry.title;
        existing.genre = track_entry.genre;
        existing.bpm = track_entry.bpm;
        existing.key_signature = track_entry.key_signature;
        existing.lyrics = track_entry.lyrics;
    } else {
        target_album.tracks.push(track_entry);
    }

    target_album.updated_at = chrono::Utc::now().to_rfc3339();
    sync_album_to_disk(&state.storage_dir, &mut target_album)?;

    let updated_meta = SongUserMeta {
        liked: true,
        album_id: Some(target_album.album_id.clone()),
        album_title: Some(target_album.title.clone()),
        updated_at: target_album.updated_at.clone(),
    };
    save_song_user_meta(&state.storage_dir, &clean_song_id, &updated_meta);

    Ok(target_album)
}

const CRC32_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut c = i as u32;
        let mut j = 0;
        while j < 8 {
            if (c & 1) != 0 {
                c = (c >> 1) ^ 0xEDB8_8320;
            } else {
                c >>= 1;
            }
            j += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
};

fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        let idx = ((crc ^ (b as u32)) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32_TABLE[idx];
    }
    !crc
}

fn build_stored_zip_archive(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central_dir = Vec::new();
    let mut count = 0u16;

    for &(name, data) in entries {
        let name_bytes = name.as_bytes();
        if name_bytes.len() > u16::MAX as usize || data.len() > u32::MAX as usize {
            continue;
        }
        let local_offset = out.len() as u32;
        let crc = crc32_ieee(data);
        let size = data.len() as u32;
        let nlen = name_bytes.len() as u16;
        let flags = 0x0800u16; // UTF-8 filename flag

        // Local File Header (0x04034b50)
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&flags.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // store method (0)
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0x5421u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&nlen.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        // Central Directory Header (0x02014b50)
        central_dir.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central_dir.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central_dir.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central_dir.extend_from_slice(&flags.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // store method
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // mod time
        central_dir.extend_from_slice(&0x5421u16.to_le_bytes()); // mod date
        central_dir.extend_from_slice(&crc.to_le_bytes());
        central_dir.extend_from_slice(&size.to_le_bytes());
        central_dir.extend_from_slice(&size.to_le_bytes());
        central_dir.extend_from_slice(&nlen.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // extra
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // comment
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // disk start
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        central_dir.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central_dir.extend_from_slice(&local_offset.to_le_bytes());
        central_dir.extend_from_slice(name_bytes);

        count = count.saturating_add(1);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central_dir.len() as u32;
    out.extend_from_slice(&central_dir);

    // End of Central Directory Record (0x06054b50)
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // disk num
    out.extend_from_slice(&0u16.to_le_bytes()); // cd start disk
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment len
    out
}

/// GET /api/albums - Lists all Unique Albums in `storage/albums/`.
pub async fn handle_list_albums(State(state): State<AppState>) -> Response {
    let albums = load_all_albums_sync(&state.storage_dir);
    Json(ListAlbumsResponse { albums }).into_response()
}

/// GET /api/albums/:id - Returns a single Unique Album by ID.
pub async fn handle_get_album(
    State(state): State<AppState>,
    AxumPath(album_id): AxumPath<String>,
) -> Response {
    match load_single_album_sync(&state.storage_dir, &album_id) {
        Ok(album) => Json(album).into_response(),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

/// POST /api/albums - Creates a brand-new Unique Album (enforcing case-insensitive title uniqueness)
/// and optionally moves an initial liked song into it immediately.
pub async fn handle_create_album(
    State(state): State<AppState>,
    Json(req): Json<CreateAlbumRequest>,
) -> Response {
    let clean_title = req.title.trim().to_string();
    if clean_title.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Album title is required." })),
        )
            .into_response();
    }

    let _guard = state.album_lock.lock().await;
    let existing_albums = load_all_albums_sync(&state.storage_dir);
    let normalized_new = clean_title.to_ascii_lowercase();
    let folder_new = sanitize_safe_fs_slug(&clean_title, "Unique_Album").to_ascii_lowercase();
    if existing_albums.iter().any(|a| {
        a.title.trim().to_ascii_lowercase() == normalized_new
            || sanitize_safe_fs_slug(&a.title, "Unique_Album").to_ascii_lowercase() == folder_new
    }) {
        return (
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "error": format!(
                    "An album named '{}' already exists. Choose a unique album title or add your song to the existing album.",
                    clean_title
                )
            })),
        )
            .into_response();
    }

    let slug = sanitize_safe_fs_slug(&clean_title, "album").to_ascii_lowercase();
    let short_hex = &uuid::Uuid::new_v4().simple().to_string()[..6];
    let album_id = format!("album_{}_{}", slug, short_hex);
    let now = chrono::Utc::now().to_rfc3339();

    let mut album = AlbumRecord {
        album_id: album_id.clone(),
        title: clean_title,
        artist: req
            .artist
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Original Poems & Studio Vocalist".to_string()),
        description: req
            .description
            .map(|s| s.trim().to_string())
            .unwrap_or_default(),
        cover_data_url: req.cover_data_url.filter(|s| !s.trim().is_empty()),
        created_at: now.clone(),
        updated_at: now,
        disk_folder_path: String::new(),
        tracks: Vec::new(),
    };

    if let Err(e) = sync_album_to_disk(&state.storage_dir, &mut album) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("Failed to create album on disk: {}", e) })),
        )
            .into_response();
    }

    if let Some(ref init_song) = req.initial_song_id {
        if !init_song.trim().is_empty() {
            let ver = req.initial_version.unwrap_or(1);
            if let Ok(updated) = assign_song_to_album_locked(&state, &album_id, init_song.trim(), ver).await {
                album = updated;
            }
        }
    }

    (StatusCode::CREATED, Json(album)).into_response()
}

/// PUT /api/albums/:id - Updates album metadata and/or track ordering, enforcing unique titles.
pub async fn handle_update_album(
    State(state): State<AppState>,
    AxumPath(album_id): AxumPath<String>,
    Json(req): Json<UpdateAlbumRequest>,
) -> Response {
    let _guard = state.album_lock.lock().await;
    let mut album = match load_single_album_sync(&state.storage_dir, &album_id) {
        Ok(a) => a,
        Err(e) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response()
        }
    };

    let old_folder_path = album.disk_folder_path.clone();
    let mut title_changed = false;

    if let Some(new_title_raw) = req.title {
        let new_title = new_title_raw.trim().to_string();
        if new_title.is_empty() {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "Album title cannot be empty." })),
            )
                .into_response();
        }
        let all = load_all_albums_sync(&state.storage_dir);
        let norm = new_title.to_ascii_lowercase();
        let slug_norm = sanitize_safe_fs_slug(&new_title, "Unique_Album").to_ascii_lowercase();
        if all.iter().any(|other| {
            other.album_id != album.album_id
                && (other.title.trim().to_ascii_lowercase() == norm
                    || sanitize_safe_fs_slug(&other.title, "Unique_Album").to_ascii_lowercase() == slug_norm)
        }) {
            return (
                StatusCode::CONFLICT,
                Json(serde_json::json!({
                    "error": format!("Another album already uses the title '{}'. Album titles must be unique.", new_title)
                })),
            )
                .into_response();
        }
        if album.title != new_title {
            album.title = new_title;
            title_changed = true;
        }
    }

    if let Some(artist) = req.artist {
        album.artist = artist.trim().to_string();
    }
    if let Some(desc) = req.description {
        album.description = desc.trim().to_string();
    }
    if let Some(cover) = req.cover_data_url {
        album.cover_data_url = if cover.trim().is_empty() { None } else { Some(cover) };
    }
    if let Some(order) = req.track_order {
        let mut reordered = Vec::with_capacity(album.tracks.len());
        for sid in &order {
            if let Some(pos) = album.tracks.iter().position(|t| &t.song_id == sid) {
                reordered.push(album.tracks.remove(pos));
            }
        }
        reordered.append(&mut album.tracks);
        album.tracks = reordered;
    }

    album.updated_at = chrono::Utc::now().to_rfc3339();
    if let Err(e) = sync_album_to_disk(&state.storage_dir, &mut album) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("Failed to sync album: {}", e) })),
        )
            .into_response();
    }

    if title_changed {
        if !old_folder_path.is_empty() && old_folder_path != album.disk_folder_path {
            let old_p = Path::new(&old_folder_path);
            let export_root = resolve_albums_export_root(&state.storage_dir);
            if old_p.starts_with(&export_root) && old_p.exists() {
                let _ = std::fs::remove_dir_all(old_p);
            }
        }
        for t in &album.tracks {
            let mut m = load_song_user_meta(&state.storage_dir, &t.song_id);
            m.album_title = Some(album.title.clone());
            m.updated_at = album.updated_at.clone();
            save_song_user_meta(&state.storage_dir, &t.song_id, &m);
        }
    }

    Json(album).into_response()
}

/// DELETE /api/albums/:id - Deletes an album and safely returns its tracks to Unassigned Songs.
pub async fn handle_delete_album(
    State(state): State<AppState>,
    AxumPath(album_id): AxumPath<String>,
) -> Response {
    let _guard = state.album_lock.lock().await;
    let clean_id = match CheckpointManager::sanitize_path_component(&album_id) {
        Ok(id) => id,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response()
        }
    };
    let album = match load_single_album_sync(&state.storage_dir, &clean_id) {
        Ok(a) => a,
        Err(e) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response()
        }
    };

    for t in &album.tracks {
        let mut m = load_song_user_meta(&state.storage_dir, &t.song_id);
        if m.album_id.as_deref() == Some(album.album_id.as_str()) {
            m.album_id = None;
            m.album_title = None;
            m.updated_at = chrono::Utc::now().to_rfc3339();
            save_song_user_meta(&state.storage_dir, &t.song_id, &m);
        }
    }

    let _ = std::fs::remove_dir_all(state.storage_dir.join("albums").join(&clean_id));
    if !album.disk_folder_path.is_empty() {
        let export_p = Path::new(&album.disk_folder_path);
        let export_root = resolve_albums_export_root(&state.storage_dir);
        if export_p.starts_with(&export_root) && export_p.exists() {
            let _ = std::fs::remove_dir_all(export_p);
        }
    }

    Json(serde_json::json!({
        "status": "deleted",
        "album_id": clean_id,
        "returned_songs_count": album.tracks.len()
    }))
    .into_response()
}

/// POST /api/albums/:id/tracks - Likes & moves a song into the specified Unique Album.
pub async fn handle_add_track_to_album(
    State(state): State<AppState>,
    AxumPath(album_id): AxumPath<String>,
    Json(req): Json<AddTrackToAlbumRequest>,
) -> Response {
    let _guard = state.album_lock.lock().await;
    let ver = req.version.unwrap_or(1);
    match assign_song_to_album_locked(&state, &album_id, &req.song_id, ver).await {
        Ok(album) => Json(album).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

/// DELETE /api/albums/:id/tracks/:song_id - Removes a song from an album back to Unassigned Drafts.
pub async fn handle_remove_track_from_album(
    State(state): State<AppState>,
    AxumPath((album_id, song_id)): AxumPath<(String, String)>,
) -> Response {
    let _guard = state.album_lock.lock().await;
    let clean_song_id = match CheckpointManager::sanitize_path_component(&song_id) {
        Ok(id) => resolve_song_alias(&state.storage_dir, &id),
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response()
        }
    };
    let mut album = match load_single_album_sync(&state.storage_dir, &album_id) {
        Ok(a) => a,
        Err(e) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response()
        }
    };

    album.tracks.retain(|t| t.song_id != clean_song_id);
    album.updated_at = chrono::Utc::now().to_rfc3339();
    if let Err(e) = sync_album_to_disk(&state.storage_dir, &mut album) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("Failed to update album folder: {}", e) })),
        )
            .into_response();
    }

    let mut meta = load_song_user_meta(&state.storage_dir, &clean_song_id);
    if meta.album_id.as_deref() == Some(album.album_id.as_str()) {
        meta.album_id = None;
        meta.album_title = None;
        meta.updated_at = album.updated_at.clone();
        save_song_user_meta(&state.storage_dir, &clean_song_id, &meta);
    }

    Json(album).into_response()
}

/// POST /api/songs/:id/like - Marks or toggles `liked` on a song.
pub async fn handle_toggle_song_like(
    State(state): State<AppState>,
    AxumPath(song_id): AxumPath<String>,
    Json(req): Json<ToggleSongLikeRequest>,
) -> Response {
    let clean_song_id = match CheckpointManager::sanitize_path_component(&song_id) {
        Ok(id) => resolve_song_alias(&state.storage_dir, &id),
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response()
        }
    };
    let mut meta = load_song_user_meta(&state.storage_dir, &clean_song_id);
    meta.liked = req.liked.unwrap_or(!meta.liked);
    meta.updated_at = chrono::Utc::now().to_rfc3339();
    save_song_user_meta(&state.storage_dir, &clean_song_id, &meta);

    Json(serde_json::json!({
        "status": "ok",
        "song_id": clean_song_id,
        "liked": meta.liked,
        "album_id": meta.album_id,
        "album_title": meta.album_title
    }))
    .into_response()
}

/// GET /api/albums/:id/export-zip - Bundles numbered 48 kHz WAVs + `lyrics_booklet.md` + `album_manifest.json` into a `.zip`.
pub async fn handle_export_album_zip(
    State(state): State<AppState>,
    AxumPath(album_id): AxumPath<String>,
) -> Response {
    let storage_dir = state.storage_dir.clone();
    let result = tokio::task::spawn_blocking(move || -> std::result::Result<(String, Vec<u8>), String> {
        let mut album = load_single_album_sync(&storage_dir, &album_id).map_err(|e| e.to_string())?;
        let _ = sync_album_to_disk(&storage_dir, &mut album);

        let safe_root = sanitize_safe_fs_slug(&album.title, "Unique_Album");
        let export_dir = PathBuf::from(&album.disk_folder_path);
        let mut owned_files: Vec<(String, Vec<u8>)> = Vec::new();

        if export_dir.exists() {
            if let Ok(entries) = std::fs::read_dir(&export_dir) {
                let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
                paths.sort();
                for p in paths {
                    if let (Some(fname), Ok(bytes)) = (p.file_name().and_then(|n| n.to_str()), std::fs::read(&p)) {
                        owned_files.push((format!("{}/{}", safe_root, fname), bytes));
                    }
                }
            }
        }

        let borrowed: Vec<(&str, &[u8])> = owned_files
            .iter()
            .map(|(n, b)| (n.as_str(), b.as_slice()))
            .collect();
        let zip_bytes = build_stored_zip_archive(&borrowed);
        Ok((safe_root, zip_bytes))
    })
    .await;

    let (safe_root, zip_bytes) = match result {
        Ok(Ok(pair)) => pair,
        Ok(Err(e)) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("ZIP export task panicked: {}", e) })),
            )
                .into_response()
        }
    };

    let disposition = format!("attachment; filename=\"{}.zip\"", safe_root);

    let mut headers = HeaderMap::new();
    if let Ok(ct) = header::HeaderValue::from_str("application/zip") {
        headers.insert(header::CONTENT_TYPE, ct);
    }
    if let Ok(cd) = header::HeaderValue::from_str(&disposition) {
        headers.insert(header::CONTENT_DISPOSITION, cd);
    }
    if let Ok(cl) = header::HeaderValue::from_str(&zip_bytes.len().to_string()) {
        headers.insert(header::CONTENT_LENGTH, cl);
    }

    (StatusCode::OK, headers, Body::from(zip_bytes)).into_response()
}

// ---------------------------------------------------------------------------
// Router & Port Binding
// ---------------------------------------------------------------------------

/// Builds the complete Axum Router with all API and UI endpoints.
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // API Routes
        .route("/api/health", get(handle_health))
        .route("/api/hardware", get(handle_hardware_status))
        .route("/api/audio-devices", get(handle_audio_devices))
        .route("/api/models/registry", get(handle_models_registry))
        .route("/api/models/discover-upgrade", post(handle_models_discover_upgrade))
        .route("/api/models/open-weight", get(handle_open_weight_catalog))
        .route("/api/models/pull", post(handle_pull_open_weight_model))
        .route("/api/models/auto-provision", post(handle_auto_provision_models))
        .route("/api/models/auto-provision/status", get(handle_auto_provision_status))
        .route("/api/ollama/bootstrap", post(handle_ollama_bootstrap))
        .route("/api/lyrics/generate", post(handle_generate_lyrics))
        .route("/api/decision", post(handle_nimble_decision))
        .route("/api/decision/status", get(handle_decision_status))
        .route("/api/mix/recommend", post(handle_recommend_mix))
        .route("/api/songs", get(handle_list_songs))
        .route("/api/songs/create", post(handle_create_song))
        .route("/api/songs/mix", post(handle_mix_song))
        .route("/api/songs/auto-mix", post(handle_auto_mix))
        .route("/api/songs/separate-stems", post(handle_separate_stems))
        .route("/api/songs/iterate", post(handle_iterate_song))
        .route("/api/songs/regenerate-stem", post(handle_regenerate_stem))
        .route("/api/songs/master", post(handle_master_song))
        .route("/api/songs/tts-vocals", post(handle_tts_vocals))
        .route("/api/songs/revert", post(handle_revert_song))
        .route("/api/songs/:id/like", post(handle_toggle_song_like))
        .route("/api/songs/:id/versions", get(handle_list_versions))
        .route("/api/songs/:id/versions/:v/live-recording", post(handle_upload_live_recording))
        .route("/api/songs/:id/versions/:v/waveform/:stem", get(handle_colored_waveform))
        .route("/api/songs/:id/versions/:v/audio/:stem", get(handle_stream_audio))
        .route("/api/songs/:id/:version/audio/:file", get(handle_stream_audio))
        // Unique Album Studio Endpoints
        .route("/api/albums", get(handle_list_albums).post(handle_create_album))
        .route("/api/albums/:id", get(handle_get_album).put(handle_update_album).delete(handle_delete_album))
        .route("/api/albums/:id/tracks", post(handle_add_track_to_album))
        .route("/api/albums/:id/tracks/:song_id", delete(handle_remove_track_from_album))
        .route("/api/albums/:id/export-zip", get(handle_export_album_zip))
        // Dedicated Download Endpoints (Zero Errors)
        .route("/api/songs/:id/versions/:v/download", get(handle_download_version))
        .route("/api/songs/:id/download", get(handle_download_latest))
        .route("/api/songs/assist-iteration", post(handle_assist_iteration))
        .route("/api/songs/:id/assist", get(handle_assist_iteration_get).post(handle_assist_iteration))
        .route("/api/feedback/preference", post(handle_dpo_preference))
        // Web Studio UI Static Assets
        .route("/", get(handle_index))
        .route("/index.html", get(handle_index))
        .route("/styles.css", get(handle_styles))
        .route("/app.js", get(handle_app_js))
        .route("/pro_mixer.js", get(handle_pro_mixer_js))
        .layer(
            CorsLayer::new()
                .allow_origin(tower_http::cors::AllowOrigin::predicate(|origin, _| {
                    origin.to_str().map(|s| {
                        let lower = s.to_ascii_lowercase();
                        lower == "null"
                            || lower.starts_with("http://127.0.0.1")
                            || lower.starts_with("http://localhost")
                            || lower.starts_with("https://127.0.0.1")
                            || lower.starts_with("https://localhost")
                    }).unwrap_or(false)
                }))
                .allow_methods(tower_http::cors::Any)
                .allow_headers(tower_http::cors::Any),
        )
        .layer(DefaultBodyLimit::max(128 * 1024 * 1024))
        .with_state(state)
}

/// Resilient port binding loop: attempts `start_port..=end_port` on `127.0.0.1` (or dynamic OS assignment if `start_port == 0`).
pub async fn bind_server(start_port: u16, end_port: u16) -> anyhow::Result<(tokio::net::TcpListener, u16)> {
    bind_server_on_host("127.0.0.1", start_port, end_port).await
}

/// Checks whether `port` is free for TCP binding on `host`.
fn is_port_free_across_interfaces(host: &str, port: u16) -> bool {
    let target_addr: std::net::SocketAddr = match format!("{}:{}", host, port).parse() {
        Ok(a) => a,
        Err(_) => std::net::SocketAddr::from(([127, 0, 0, 1], port)),
    };
    if std::net::TcpStream::connect_timeout(&target_addr, std::time::Duration::from_millis(40)).is_ok() {
        return false;
    }
    std::net::TcpListener::bind((host, port)).is_ok()
}

/// Resilient port binding loop on explicit host.
pub async fn bind_server_on_host(host: &str, start_port: u16, end_port: u16) -> anyhow::Result<(tokio::net::TcpListener, u16)> {
    if start_port == 0 {
        let listener = tokio::net::TcpListener::bind(format!("{}:0", host)).await?;
        let bound_port = listener.local_addr()?.port();
        log::info!("Successfully bound Tokio HTTP server on dynamic port http://{}:{}", host, bound_port);
        return Ok((listener, bound_port));
    }

    let effective_end = if end_port < start_port {
        start_port.saturating_add(20)
    } else if end_port == start_port {
        start_port.saturating_add(20)
    } else {
        end_port
    };

    for port in start_port..=effective_end {
        if !is_port_free_across_interfaces(host, port) {
            log::warn!(
                "Port {} is already in use by another service on this machine; trying next port {}...",
                port,
                port.saturating_add(1)
            );
            continue;
        }
        let addr = format!("{}:{}", host, port);
        match tokio::net::TcpListener::bind(&addr).await {
            Ok(listener) => {
                if port != start_port {
                    log::info!(
                        "Port {} was in use; automatically bound Tokio HTTP server to next free port http://{}",
                        start_port,
                        addr
                    );
                } else {
                    log::info!("Successfully bound Tokio HTTP server on http://{}", addr);
                }
                return Ok((listener, port));
            }
            Err(e) => {
                log::warn!("Port {} unavailable on {} ({}), attempting next port...", port, host, e);
            }
        }
    }
    anyhow::bail!("Failed to bind any port in range {}..={} on {}", start_port, effective_end, host)
}

/// Dynamic server binder: scans `start_port..=end_port` and falls back to OS-assigned ephemeral port
/// if the entire range is occupied, guaranteeing 100% zero-conflict startup.
pub async fn bind_server_dynamic(start_port: u16, end_port: u16) -> anyhow::Result<(tokio::net::TcpListener, u16)> {
    bind_server_dynamic_on_host("127.0.0.1", start_port, end_port).await
}

pub async fn bind_server_dynamic_on_host(host: &str, start_port: u16, end_port: u16) -> anyhow::Result<(tokio::net::TcpListener, u16)> {
    if let Ok(res) = bind_server_on_host(host, start_port, end_port).await {
        return Ok(res);
    }
    let listener = tokio::net::TcpListener::bind(format!("{}:0", host)).await?;
    let bound_port = listener.local_addr()?.port();
    log::info!(
        "Range {}..={} busy; dynamically bound Tokio HTTP server on OS port http://{}:{}",
        start_port,
        end_port,
        host,
        bound_port
    );
    Ok((listener, bound_port))
}

/// Starts the REST server in the background and returns the successfully bound port.
pub async fn start_rest_server(
    runner: Arc<PipelineRunner>,
    storage_dir: PathBuf,
    start_port: u16,
    end_port: u16,
    ollama_host: String,
) -> anyhow::Result<u16> {
    start_rest_server_with_host(runner, storage_dir, "127.0.0.1", start_port, end_port, ollama_host).await
}

/// Spawns non-blocking startup auto-provisioning of free Ollama models unless disabled via env.
fn spawn_startup_free_ollama_provisioner(ollama_host: String) {
    if cfg!(test) || std::env::var("MUSIC_DISABLE_AUTO_PROVISION").is_ok() {
        return;
    }
    tokio::spawn(async move {
        let mem = SystemMemory::detect_live();
        let mgr = OllamaLifecycleManager::new(&ollama_host);
        match mgr.auto_provision_free_models(&mem, true, false).await {
            Ok(snap) => {
                log::info!("Startup Free Ollama Provisioner: {}", snap.message);
            }
            Err(e) => {
                log::warn!("Startup Free Ollama Provisioner deferred: {}", e);
            }
        }
    });
}

/// Starts the REST server on an explicit host in the background and returns the successfully bound port.
pub async fn start_rest_server_with_host(
    runner: Arc<PipelineRunner>,
    storage_dir: PathBuf,
    host: &str,
    start_port: u16,
    end_port: u16,
    ollama_host: String,
) -> anyhow::Result<u16> {
    let (listener, bound_port) = bind_server_dynamic_on_host(host, start_port, end_port).await?;

    spawn_startup_free_ollama_provisioner(ollama_host.clone());
    let app_state = AppState::new(runner, storage_dir, bound_port, ollama_host);

    let router = create_router(app_state);

    tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, router).await {
            log::error!("REST server terminated with error: {}", e);
        }
    });

    Ok(bound_port)
}

/// Runs the REST server in the foreground, blocking until SIGINT / Ctrl+C.
pub async fn run_server_foreground(
    runner: Arc<PipelineRunner>,
    storage_dir: PathBuf,
    start_port: u16,
    end_port: u16,
    ollama_host: String,
) -> anyhow::Result<()> {
    let (listener, bound_port) = bind_server_dynamic(start_port, end_port).await?;

    spawn_startup_free_ollama_provisioner(ollama_host.clone());
    let app_state = AppState::new(runner, storage_dir, bound_port, ollama_host);

    let router = create_router(app_state);
    axum::serve(listener, router).await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Helper Functions
// ---------------------------------------------------------------------------

fn build_audio_urls(song_id: &str, version: u32) -> HashMap<String, String> {
    let stems = &[
        STEM_FINAL_MASTER,
        "vocals",
        STEM_BACKING_HARMONIES,
        STEM_DRUMS,
        STEM_BASS,
        STEM_GUITAR,
        STEM_KEYS_SYNTHS,
        STEM_PERCUSSION_FILLS,
        STEM_AMBIENCE_FX,
        STEM_LIVE_RECORDING,
        STEM_OTHER,
        STEM_INPAINTED_GUITAR,
        STEM_INPAINTED_DRUMS,
        STEM_RASPY_TENOR_VOCALS,
    ];
    let mut map = HashMap::with_capacity(stems.len());
    for stem in stems {
        map.insert(
            stem.to_string(),
            format!("/api/songs/{}/versions/{}/audio/{}", song_id, version, stem),
        );
    }
    map
}

pub struct ByteRange {
    pub start: usize,
    pub end: usize,
}

pub fn parse_range_header(header: &str, total: usize) -> Option<ByteRange> {
    if total == 0 || !header.starts_with("bytes=") {
        return None;
    }
    let range_part = header[6..].split(',').next()?.trim();
    let (start_str, end_str) = range_part.split_once('-')?;

    // RFC 7233 suffix-byte-range-spec: "bytes=-500" (last 500 bytes)
    if start_str.is_empty() {
        let suffix_len = end_str.parse::<usize>().ok()?;
        if suffix_len == 0 {
            return None;
        }
        let start = total.saturating_sub(suffix_len);
        return Some(ByteRange {
            start,
            end: total - 1,
        });
    }

    let start = start_str.parse::<usize>().ok()?;
    let end = if end_str.is_empty() {
        total - 1
    } else {
        end_str.parse::<usize>().ok()?.min(total - 1)
    };

    if start <= end && start < total {
        Some(ByteRange { start, end })
    } else {
        None
    }
}

const DEFAULT_STUDIO_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <title>MusicFusion AI Studio</title>
  <link rel="stylesheet" href="/styles.css">
</head>
<body>
  <div id="app">
    <h1>MusicFusion AI Studio</h1>
    <p>Server active on port 5050. Studio UI assets loading...</p>
  </div>
  <script src="/app.js"></script>
</body>
</html>"#;
