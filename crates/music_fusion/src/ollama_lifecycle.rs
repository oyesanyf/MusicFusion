//! Automatic Ollama Detection, Silent Installation, Daemon Startup,
//! and Dynamic Available Memory Model Sizing Engine.
//!
//! Strictly complies with:
//! 1. The Dynamic Available Memory Law (Anti-OOM): sizing based strictly on runtime
//!    free RAM and free GPU VRAM, never total physical RAM, with zero `-coder` suffixes.
//! 2. The Universal Zero-Touch PATH & Environment Protection Protocol: process-scoped
//!    `PATH` updates only (`std::env::set_var("PATH", ...)`), never mutating system/user registry.
//! 3. Fast 400ms timeout health probes to prevent UI and server freezes.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::{RwLock, Semaphore};

use crate::error::Result;
use crate::memory::{create_hidden_command, SystemMemory};

/// Single planned free Ollama model entry with live download/install state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FreeOllamaModelStatus {
    pub role: String,
    pub model: String,
    pub min_free_ram_gb: f64,
    pub installed: bool,
    pub pulling: bool,
    pub progress_pct: f32,
    pub status_text: String,
}

/// Live machine-wide snapshot of automatic free Ollama model provisioning.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct OllamaAutoProvisionSnapshot {
    pub ollama_running: bool,
    pub ollama_installed: bool,
    pub endpoint: String,
    pub free_ram_gb: f64,
    pub free_vram_mb: f64,
    pub in_progress: bool,
    pub ready_count: usize,
    pub total_count: usize,
    pub current_model: Option<String>,
    pub current_status: String,
    pub current_progress_pct: f32,
    pub planned_models: Vec<FreeOllamaModelStatus>,
    pub installed_models: Vec<String>,
    pub message: String,
    pub updated_at: String,
}

static PROVISION_SNAPSHOT: OnceLock<Arc<RwLock<OllamaAutoProvisionSnapshot>>> = OnceLock::new();
static ACTIVE_OLLAMA_PULLS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
static OLLAMA_PULL_SEMAPHORE: OnceLock<Arc<Semaphore>> = OnceLock::new();

fn provision_snapshot_lock() -> &'static Arc<RwLock<OllamaAutoProvisionSnapshot>> {
    PROVISION_SNAPSHOT.get_or_init(|| Arc::new(RwLock::new(OllamaAutoProvisionSnapshot::default())))
}

fn active_pulls_set() -> &'static Mutex<HashSet<String>> {
    ACTIVE_OLLAMA_PULLS.get_or_init(|| Mutex::new(HashSet::new()))
}

fn pull_semaphore() -> &'static Arc<Semaphore> {
    OLLAMA_PULL_SEMAPHORE.get_or_init(|| Arc::new(Semaphore::new(1)))
}

/// Live operational status of the Ollama runtime and active models.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OllamaStatus {
    pub running: bool,
    pub installed: bool,
    pub endpoint: String,
    pub recommended_model: String,
    pub installed_models: Vec<String>,
    pub free_ram_gb: f64,
    pub free_vram_mb: f64,
    pub install_path: Option<String>,
    pub message: String,
}

/// Tags response contract from Ollama `/api/tags`.
#[derive(Debug, Clone, Deserialize)]
struct OllamaTagsResponse {
    #[serde(default)]
    models: Vec<OllamaTagItem>,
}

#[derive(Debug, Clone, Deserialize)]
struct OllamaTagItem {
    name: String,
}

/// Ollama Lifecycle and Memory Sizing Manager.
#[derive(Clone)]
pub struct OllamaLifecycleManager {
    endpoint: String,
    probe_client: Client,
    http_client: Client,
    pull_client: Client,
}

impl Default for OllamaLifecycleManager {
    fn default() -> Self {
        Self::new("http://127.0.0.1:11434")
    }
}

impl OllamaLifecycleManager {
    /// Construct a manager for the given Ollama HTTP endpoint.
    pub fn new(endpoint: impl Into<String>) -> Self {
        let ep = endpoint.into().trim_end_matches('/').to_string();

        let probe_client = Client::builder()
            .no_proxy()
            .connect_timeout(Duration::from_millis(400))
            .timeout(Duration::from_millis(400))
            .build()
            .unwrap_or_default();

        let http_client = Client::builder()
            .no_proxy()
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_default();

        // Dedicated long-running streaming pull client (30 min cap so multi-GB GGUF pulls never abort at 30s)
        let pull_client = Client::builder()
            .no_proxy()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(1800))
            .build()
            .unwrap_or_default();

        Self {
            endpoint: ep,
            probe_client,
            http_client,
            pull_client,
        }
    }

    /// Returns the latest in-memory snapshot of free Ollama auto-provisioning progress.
    pub async fn current_provision_snapshot() -> OllamaAutoProvisionSnapshot {
        provision_snapshot_lock().read().await.clone()
    }

    /// Fast health probe with a strict 400ms timeout.
    pub async fn probe(&self) -> bool {
        let url = format!("{}/api/tags", self.endpoint);
        let fut = self.probe_client.get(&url).send();
        match tokio::time::timeout(Duration::from_millis(400), fut).await {
            Ok(Ok(resp)) => resp.status().is_success(),
            _ => false,
        }
    }

    /// Sizing models strictly evaluating runtime free/available memory, NEVER total physical RAM.
    /// - Free RAM >= 48 GB OR Free VRAM >= 24 GB -> `qwen2.5:32b`
    /// - Free RAM >= 24 GB OR Free VRAM >= 14 GB -> `qwen2.5:14b`
    /// - Free RAM >= 12 GB OR Free VRAM >= 4.5 GB -> `qwen2.5:7b`
    /// - Free RAM >= 6 GB OR Free VRAM >= 2 GB -> `qwen2.5:3b`
    /// - Free RAM < 6 GB -> `qwen2.5:1.5b`
    ///
    /// Never appends `-coder` suffixes that trigger silent 404 aborts.
    pub fn size_model_for_memory(free_ram_gb: f64, free_vram_mb: f64) -> String {
        let free_vram_gb = free_vram_mb / 1024.0;
        if free_ram_gb >= 48.0 || free_vram_gb >= 24.0 {
            "qwen2.5:32b".to_string()
        } else if free_ram_gb >= 24.0 || free_vram_gb >= 14.0 {
            "qwen2.5:14b".to_string()
        } else if free_ram_gb >= 12.0 || free_vram_gb >= 4.5 {
            "qwen2.5:7b".to_string()
        } else if free_ram_gb >= 6.0 || free_vram_gb >= 2.0 {
            "qwen2.5:3b".to_string()
        } else {
            "qwen2.5:1.5b".to_string()
        }
    }

    /// Locate `ollama.exe` / `ollama` executable on the host system.
    pub fn find_ollama_binary() -> Option<PathBuf> {
        // 1. Process PATH check
        if let Ok(path_var) = std::env::var("PATH") {
            for entry in std::env::split_paths(&path_var) {
                let candidate = entry.join("ollama.exe");
                if candidate.is_file() {
                    return Some(candidate);
                }
                let candidate_unix = entry.join("ollama");
                if candidate_unix.is_file() {
                    return Some(candidate_unix);
                }
            }
        }

        // 2. Standard Windows installation paths
        #[cfg(windows)]
        {
            if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
                let candidate = PathBuf::from(local_app_data).join("Programs").join("Ollama").join("ollama.exe");
                if candidate.is_file() {
                    Self::prepend_to_process_path(&candidate);
                    return Some(candidate);
                }
            }

            if let Ok(prog_files) = std::env::var("ProgramFiles") {
                let candidate = PathBuf::from(prog_files).join("Ollama").join("ollama.exe");
                if candidate.is_file() {
                    Self::prepend_to_process_path(&candidate);
                    return Some(candidate);
                }
            }

            let fallback_candidates = [
                r"C:\Users\oyesanyf\AppData\Local\Programs\Ollama\ollama.exe",
                r"C:\Program Files\Ollama\ollama.exe",
            ];
            for cand in &fallback_candidates {
                let p = PathBuf::from(cand);
                if p.is_file() {
                    Self::prepend_to_process_path(&p);
                    return Some(p);
                }
            }
        }

        None
    }

    /// Add directory to process-scoped `PATH` only (strictly obeying Zero-Touch PATH Law).
    fn prepend_to_process_path(bin_path: &Path) {
        if let Some(parent) = bin_path.parent() {
            if let Ok(curr_path) = std::env::var("PATH") {
                let parent_str = parent.to_string_lossy();
                if !curr_path.contains(&*parent_str) {
                    #[cfg(windows)]
                    let new_path = format!("{};{}", parent_str, curr_path);
                    #[cfg(not(windows))]
                    let new_path = format!("{}:{}", parent_str, curr_path);

                    std::env::set_var("PATH", new_path);
                    log::info!("Prepended {} to process-scoped PATH", parent.display());
                }
            }
        }
    }

    /// Ensure Ollama is installed on the system; installs silently via winget or setup binary if missing.
    pub async fn ensure_installed() -> Result<Option<PathBuf>> {
        if let Some(bin) = Self::find_ollama_binary() {
            return Ok(Some(bin));
        }

        log::warn!("Ollama binary not found on system. Initiating silent installation...");

        #[cfg(windows)]
        {
            // 1. Try silent winget install with CREATE_NO_WINDOW
            log::info!("Attempting winget install Ollama.Ollama --silent...");
            let winget_res = create_hidden_command("winget")
                .args([
                    "install",
                    "--id",
                    "Ollama.Ollama",
                    "-e",
                    "--silent",
                    "--accept-package-agreements",
                    "--accept-source-agreements",
                ])
                .status();

            if let Ok(status) = winget_res {
                if status.success() {
                    log::info!("Winget silent install completed successfully.");
                    tokio::time::sleep(Duration::from_millis(1500)).await;
                    if let Some(bin) = Self::find_ollama_binary() {
                        return Ok(Some(bin));
                    }
                }
            }

            // 2. Fallback: Download OllamaSetup.exe to %TEMP% and run /SILENT /NORESTART
            log::info!("Winget unavailable or failed; downloading official OllamaSetup.exe...");
            let temp_dir = std::env::temp_dir();
            let installer_path = temp_dir.join("OllamaSetup.exe");

            let dl_client = Client::builder()
                .timeout(Duration::from_secs(60))
                .build()
                .unwrap_or_default();

            let resp = dl_client.get("https://ollama.com/download/OllamaSetup.exe").send().await;
            if let Ok(r) = resp {
                if r.status().is_success() {
                    if let Ok(bytes) = r.bytes().await {
                        let _ = std::fs::write(&installer_path, bytes);
                        if installer_path.exists() {
                            let _ = create_hidden_command(&installer_path)
                                .args(["/SILENT", "/NORESTART"])
                                .status();
                            let _ = std::fs::remove_file(&installer_path);
                            tokio::time::sleep(Duration::from_millis(2000)).await;
                            if let Some(bin) = Self::find_ollama_binary() {
                                return Ok(Some(bin));
                            }
                        }
                    }
                }
            }
        }

        Ok(Self::find_ollama_binary())
    }

    /// Spawns `ollama serve` background daemon with CREATE_NO_WINDOW if not already running.
    pub async fn ensure_daemon_running(&self) -> Result<bool> {
        if self.probe().await {
            return Ok(true);
        }

        let bin = match Self::find_ollama_binary() {
            Some(b) => b,
            None => match Self::ensure_installed().await? {
                Some(b) => b,
                None => {
                    log::warn!("Could not start Ollama: executable not found and auto-install was unavailable.");
                    return Ok(false);
                }
            },
        };

        log::info!("Spawning background Ollama daemon via {}...", bin.display());
        let spawn_res = create_hidden_command(&bin)
            .arg("serve")
            .spawn();

        if spawn_res.is_err() {
            log::error!("Failed to spawn Ollama daemon process");
            return Ok(false);
        }

        // Wait up to 3.5 seconds with 250ms fast polling for probe to become active
        for _ in 0..14 {
            tokio::time::sleep(Duration::from_millis(250)).await;
            if self.probe().await {
                log::info!("Ollama daemon successfully booted and responding at {}", self.endpoint);
                return Ok(true);
            }
        }

        Ok(self.probe().await)
    }

    /// List installed models from `/api/tags`.
    pub async fn list_installed_tags(&self) -> Vec<String> {
        let url = format!("{}/api/tags", self.endpoint);
        let resp = self.probe_client.get(&url).send().await;
        if let Ok(r) = resp {
            if r.status().is_success() {
                if let Ok(tags) = r.json::<OllamaTagsResponse>().await {
                    return tags.models.into_iter().map(|m| m.name.to_lowercase()).collect();
                }
            }
        }
        Vec::new()
    }

    /// Exact & family-aware check for whether a free Ollama model is already installed locally.
    pub fn is_model_installed(installed_models: &[String], requested: &str) -> bool {
        let req_low = requested.trim().to_ascii_lowercase();
        let req_base = req_low.split(':').next().unwrap_or(&req_low);
        let req_has_explicit_tag = req_low.contains(':') && !req_low.ends_with(":latest");

        installed_models.iter().any(|tag| {
            let t = tag.trim().to_ascii_lowercase();
            if t == req_low {
                return true;
            }
            if !req_has_explicit_tag && (t == req_base || t == format!("{}:latest", req_base)) {
                return true;
            }
            // Any locally installed Bespoke-Nimble 9B GGUF satisfies the Nimble decision role
            if req_low.contains("bespoke-nimble") && t.contains("bespoke-nimble") {
                return true;
            }
            false
        })
    }

    /// Computes the memory-safe suite of 100% free Ollama models sized strictly against
    /// runtime available RAM and free GPU VRAM (Dynamic Available Memory Law, zero `-coder` tags).
    pub fn plan_free_ollama_models(
        free_ram_gb: f64,
        free_vram_mb: f64,
        include_companions: bool,
    ) -> Vec<FreeOllamaModelStatus> {
        let primary = Self::size_model_for_memory(free_ram_gb, free_vram_mb);
        let mut plan = Vec::with_capacity(5);
        let mut seen = HashSet::new();

        let mut push_item = |role: &str, model: String, min_ram: f64| {
            let key = model.to_ascii_lowercase();
            if seen.insert(key) {
                plan.push(FreeOllamaModelStatus {
                    role: role.to_string(),
                    model,
                    min_free_ram_gb: min_ram,
                    installed: false,
                    pulling: false,
                    progress_pct: 0.0,
                    status_text: "pending".to_string(),
                });
            }
        };

        push_item("Primary Producer & Lyricist", primary.clone(), 4.0);

        if include_companions {
            // Fast low-latency lyricist / mix copilot tier
            let fast_tier = if free_ram_gb >= 10.0 {
                "qwen2.5:7b"
            } else if free_ram_gb >= 6.0 {
                "qwen2.5:3b"
            } else {
                "qwen2.5:1.5b"
            };
            if !fast_tier.eq_ignore_ascii_case(&primary) {
                push_item("Fast Lyric & Mix Co-Pilot", fast_tier.to_string(), 6.0);
            }

            // Diverse second specialist for multi-model producer panel deliberation
            if free_ram_gb >= 16.0 {
                push_item("Diverse Arranger Specialist", "mistral:latest".to_string(), 16.0);
            } else if free_ram_gb >= 8.0 {
                push_item("Diverse Arranger Specialist", "gemma2:2b".to_string(), 8.0);
            }

            // Free local vision model for album-cover / visual mood prompts
            if free_ram_gb >= 8.0 {
                push_item("Visual Mood Analyzer", "moondream:latest".to_string(), 8.0);
            }

            // Free Hugging Face GGUF Nimble decision model pullable natively through Ollama
            if free_ram_gb >= 16.0 {
                push_item(
                    "Nimble Decision Gate",
                    "hf.co/ggml-org/Bespoke-Nimble-9B-v3-GGUF:Q4_K_M".to_string(),
                    16.0,
                );
            }
        }

        plan
    }

    /// Streams `POST /api/pull` with a 30-minute timeout, updating live `%` progress in `PROVISION_SNAPSHOT`.
    pub async fn pull_model_streaming(&self, model: &str) -> bool {
        let model_name = model.trim().to_string();
        if model_name.is_empty() {
            return false;
        }
        let key = model_name.to_ascii_lowercase();
        {
            let mut active = active_pulls_set().lock().unwrap_or_else(|e| e.into_inner());
            if !active.insert(key.clone()) {
                log::info!("Skipping duplicate pull for already-queued Ollama model '{}'", model_name);
                return true;
            }
        }

        let _permit = pull_semaphore().acquire().await;
        log::info!("Auto-provisioning free Ollama model '{}' via streaming /api/pull...", model_name);

        {
            let mut snap = provision_snapshot_lock().write().await;
            snap.in_progress = true;
            snap.current_model = Some(model_name.clone());
            snap.current_status = format!("Downloading {}", model_name);
            snap.current_progress_pct = 0.0;
            snap.updated_at = chrono::Utc::now().to_rfc3339();
            for item in &mut snap.planned_models {
                if item.model.eq_ignore_ascii_case(&model_name) {
                    item.pulling = true;
                    item.status_text = "pulling".to_string();
                }
            }
        }

        let url = format!("{}/api/pull", self.endpoint);
        let body = serde_json::json!({
            "name": model_name,
            "stream": true,
        });

        let mut succeeded = false;
        if let Ok(mut resp) = self.pull_client.post(&url).json(&body).send().await {
            if resp.status().is_success() {
                let mut leftover = String::new();
                while let Ok(Some(chunk)) = resp.chunk().await {
                    let chunk_str = String::from_utf8_lossy(&chunk);
                    leftover.push_str(&chunk_str);
                    while let Some(nl) = leftover.find('\n') {
                        let line = leftover[..nl].trim().to_string();
                        leftover.drain(..=nl);
                        if line.is_empty() {
                            continue;
                        }
                        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) {
                            let st = val
                                .get("status")
                                .and_then(|v| v.as_str())
                                .unwrap_or("downloading")
                                .to_string();
                            let total = val.get("total").and_then(|v| v.as_f64()).unwrap_or(0.0);
                            let completed = val.get("completed").and_then(|v| v.as_f64()).unwrap_or(0.0);
                            let pct = if total > 0.0 {
                                ((completed / total) * 100.0).clamp(0.0, 100.0) as f32
                            } else if st.eq_ignore_ascii_case("success") {
                                100.0
                            } else {
                                0.0
                            };
                            if st.eq_ignore_ascii_case("success") {
                                succeeded = true;
                            }
                            let mut snap = provision_snapshot_lock().write().await;
                            snap.current_status = st.clone();
                            if pct > 0.0 {
                                snap.current_progress_pct = pct;
                            }
                            snap.updated_at = chrono::Utc::now().to_rfc3339();
                            for item in &mut snap.planned_models {
                                if item.model.eq_ignore_ascii_case(&model_name) {
                                    item.status_text = st.clone();
                                    if pct > 0.0 {
                                        item.progress_pct = pct;
                                    }
                                    if succeeded {
                                        item.installed = true;
                                        item.pulling = false;
                                        item.progress_pct = 100.0;
                                    }
                                }
                            }
                        }
                    }
                }
                if !succeeded {
                    // Verify via /api/tags in case final success line was chunk-terminated without newline
                    let tags = self.list_installed_tags().await;
                    succeeded = Self::is_model_installed(&tags, &model_name);
                }
            }
        }

        // Update final snapshot counts
        let latest_tags = self.list_installed_tags().await;
        {
            let mut snap = provision_snapshot_lock().write().await;
            snap.installed_models = latest_tags.clone();
            for item in &mut snap.planned_models {
                if item.model.eq_ignore_ascii_case(&model_name) {
                    item.pulling = false;
                    if succeeded || Self::is_model_installed(&latest_tags, &item.model) {
                        item.installed = true;
                        item.progress_pct = 100.0;
                        item.status_text = "ready".to_string();
                    } else {
                        item.status_text = "retry_later".to_string();
                    }
                }
            }
            snap.ready_count = snap.planned_models.iter().filter(|m| m.installed).count();
            snap.total_count = snap.planned_models.len();
            snap.updated_at = chrono::Utc::now().to_rfc3339();
        }

        {
            let mut active = active_pulls_set().lock().unwrap_or_else(|e| e.into_inner());
            active.remove(&key);
        }

        succeeded
    }

    /// Trigger non-blocking deduplicated background pull of a missing free Ollama model.
    pub async fn trigger_model_pull_background(&self, model: &str) {
        let mgr = self.clone();
        let target = model.trim().to_string();
        if target.is_empty() {
            return;
        }
        tokio::spawn(async move {
            let _ = mgr.pull_model_streaming(&target).await;
            let mut snap = provision_snapshot_lock().write().await;
            let any_pulling = snap.planned_models.iter().any(|m| m.pulling);
            if !any_pulling {
                snap.in_progress = false;
                snap.current_model = None;
                snap.current_status = "idle".to_string();
            }
        });
    }

    /// Automatically provisions all memory-safe free Ollama models (starting Ollama silently if
    /// installed, querying `/api/tags`, and streaming background pulls for any missing models).
    pub async fn auto_provision_free_models(
        &self,
        mem: &SystemMemory,
        include_companions: bool,
        wait_for_completion: bool,
    ) -> Result<OllamaAutoProvisionSnapshot> {
        let binary_path = Self::find_ollama_binary();
        let installed = binary_path.is_some();
        let free_vram_mb = mem.free_vram_mb();

        let mut running = self.probe().await;
        if !running && installed {
            let _ = self.ensure_daemon_running().await;
            running = self.probe().await;
        }

        let mut planned = Self::plan_free_ollama_models(mem.free_ram_gb, free_vram_mb, include_companions);
        let installed_models = if running {
            self.list_installed_tags().await
        } else {
            Vec::new()
        };

        let mut missing_models: Vec<String> = Vec::new();
        for item in &mut planned {
            if Self::is_model_installed(&installed_models, &item.model) {
                item.installed = true;
                item.progress_pct = 100.0;
                item.status_text = "ready".to_string();
            } else if running {
                item.status_text = "queued".to_string();
                missing_models.push(item.model.clone());
            } else {
                item.status_text = "ollama_offline".to_string();
            }
        }

        let ready_count = planned.iter().filter(|m| m.installed).count();
        let total_count = planned.len();
        let in_progress = running && !missing_models.is_empty();
        let message = if !running {
            if installed {
                "Ollama binary found on disk but daemon is offline.".to_string()
            } else {
                "Ollama not installed yet. Click 'Auto-Provision Free Models' to install silently.".to_string()
            }
        } else if missing_models.is_empty() {
            format!(
                "All {}/{} memory-sized free Ollama models are already installed and ready ({} total local models).",
                ready_count,
                total_count,
                installed_models.len()
            )
        } else {
            format!(
                "Ollama active ({}/{} ready). Auto-provisioning {} missing free model(s): {}",
                ready_count,
                total_count,
                missing_models.len(),
                missing_models.join(", ")
            )
        };

        let snapshot = OllamaAutoProvisionSnapshot {
            ollama_running: running,
            ollama_installed: installed,
            endpoint: self.endpoint.clone(),
            free_ram_gb: mem.free_ram_gb,
            free_vram_mb,
            in_progress,
            ready_count,
            total_count,
            current_model: missing_models.first().cloned(),
            current_status: if in_progress { "starting_pull".to_string() } else { "ready".to_string() },
            current_progress_pct: if in_progress { 0.0 } else { 100.0 },
            planned_models: planned,
            installed_models,
            message,
            updated_at: chrono::Utc::now().to_rfc3339(),
        };

        {
            let mut lock = provision_snapshot_lock().write().await;
            *lock = snapshot.clone();
        }

        if running && !missing_models.is_empty() {
            let mgr = self.clone();
            let handle = tokio::spawn(async move {
                for model in missing_models {
                    let _ = mgr.pull_model_streaming(&model).await;
                }
                let latest = mgr.list_installed_tags().await;
                let mut snap = provision_snapshot_lock().write().await;
                snap.installed_models = latest.clone();
                for item in &mut snap.planned_models {
                    if Self::is_model_installed(&latest, &item.model) {
                        item.installed = true;
                        item.pulling = false;
                        item.progress_pct = 100.0;
                        item.status_text = "ready".to_string();
                    }
                }
                snap.ready_count = snap.planned_models.iter().filter(|m| m.installed).count();
                snap.total_count = snap.planned_models.len();
                snap.in_progress = false;
                snap.current_model = None;
                snap.current_status = "completed".to_string();
                snap.current_progress_pct = 100.0;
                snap.message = format!(
                    "Free Ollama auto-provisioning complete ({}/{} ready, {} total local models).",
                    snap.ready_count,
                    snap.total_count,
                    snap.installed_models.len()
                );
                snap.updated_at = chrono::Utc::now().to_rfc3339();
            });

            if wait_for_completion {
                let _ = handle.await;
                return Ok(Self::current_provision_snapshot().await);
            }
        }

        Ok(snapshot)
    }

    /// Comprehensive bootstrap: probes daemon, installs/starts if needed, calculates memory sizing,
    /// checks installed models, and auto-provisions missing free models in the background.
    pub async fn bootstrap(&self, mem: &SystemMemory) -> Result<OllamaStatus> {
        let binary_path = Self::find_ollama_binary();
        let recommended_model = Self::size_model_for_memory(mem.free_ram_gb, mem.free_vram_mb());
        let snap = self.auto_provision_free_models(mem, true, false).await?;

        Ok(OllamaStatus {
            running: snap.ollama_running,
            installed: snap.ollama_installed,
            endpoint: snap.endpoint,
            recommended_model,
            installed_models: snap.installed_models,
            free_ram_gb: snap.free_ram_gb,
            free_vram_mb: snap.free_vram_mb,
            install_path: binary_path.map(|p| p.to_string_lossy().to_string()),
            message: snap.message,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dynamic_available_memory_law_no_coder_suffix() {
        assert_eq!(OllamaLifecycleManager::size_model_for_memory(64.0, 1024.0), "qwen2.5:32b");
        assert_eq!(OllamaLifecycleManager::size_model_for_memory(30.0, 1024.0), "qwen2.5:14b");
        assert_eq!(OllamaLifecycleManager::size_model_for_memory(14.0, 1024.0), "qwen2.5:7b");
        assert_eq!(OllamaLifecycleManager::size_model_for_memory(8.0, 1024.0), "qwen2.5:3b");
        assert_eq!(OllamaLifecycleManager::size_model_for_memory(4.0, 512.0), "qwen2.5:1.5b");

        let plan = OllamaLifecycleManager::plan_free_ollama_models(64.0, 2048.0, true);
        assert!(plan.iter().all(|m| !m.model.contains("-coder")));
        assert!(plan.iter().any(|m| m.model == "qwen2.5:32b"));
        assert!(plan.iter().any(|m| m.model == "mistral:latest"));
        assert!(plan.iter().any(|m| m.model == "moondream:latest"));
    }

    #[test]
    fn test_exact_tag_and_nimble_installed_matching() {
        let installed = vec![
            "qwen2.5:1.5b".to_string(),
            "mistral:latest".to_string(),
            "bespoke-nimble:9b".to_string(),
        ];
        // Having 1.5b must NOT falsely satisfy 32b tier
        assert!(!OllamaLifecycleManager::is_model_installed(&installed, "qwen2.5:32b"));
        assert!(OllamaLifecycleManager::is_model_installed(&installed, "qwen2.5:1.5b"));
        assert!(OllamaLifecycleManager::is_model_installed(&installed, "mistral:latest"));
        assert!(OllamaLifecycleManager::is_model_installed(
            &installed,
            "hf.co/ggml-org/Bespoke-Nimble-9B-v3-GGUF:Q4_K_M"
        ));
    }
}
