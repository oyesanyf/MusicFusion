//! music_cli: Command-line interface, Web Studio REST server, and MCP stdio server.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

use std::sync::Arc;
use clap::Parser;
use music_cli::browser;
use music_cli::cli_args::CliArgs;
use music_cli::mcp_server;
use music_cli::presets;
use music_cli::rest_server;
use music_pipeline::runner::{PipelineConfig, PipelineRunner};

/// On Windows, `music_cli` uses the `windows` subsystem so launching the app never creates
/// a DOS/console window. When invoked interactively from an existing terminal without redirected
/// stdio pipes, attach quietly to the parent console so CLI flags (`--help`, etc.) still print.
#[cfg(windows)]
fn attach_parent_console_if_needed() {
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;
    const FILE_TYPE_UNKNOWN: u32 = 0;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(n_std_handle: u32) -> isize;
        fn GetFileType(h_file: isize) -> u32;
        fn AttachConsole(dw_process_id: u32) -> i32;
    }

    unsafe {
        let h_out = GetStdHandle(STD_OUTPUT_HANDLE);
        if h_out == 0 || h_out == -1 || GetFileType(h_out) == FILE_TYPE_UNKNOWN {
            let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

#[cfg(not(windows))]
fn attach_parent_console_if_needed() {}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    attach_parent_console_if_needed();
    let args = CliArgs::parse();

    let runner_config = PipelineConfig::default()
        .with_storage_dir(&args.storage_dir)
        .with_pure_rust_mode(args.pure_rust || args.engine_mode == "pure_rust");
    let runner = Arc::new(PipelineRunner::new(runner_config)?);

    // 1. MCP stdio mode (never launches browser, stderr logging only)
    if args.mcp {
        return mcp_server::run_mcp_server(runner).await;
    }

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    // 1b. Hugging Face Music Model Auto-Discovery & Upgrade CLI command
    if args.update_models {
        println!("🔄 Auto-Discovering & Upgrading Hugging Face Music & Vocal Models...");
        let mem = music_fusion::memory::SystemMemory::detect_live();
        mem.print_telemetry();
        let engine = music_fusion::hf_model_discovery::HfModelDiscoveryEngine::new(
            args.storage_dir.join("hf_music_models_registry.json"),
        );
        let registry = engine.evaluate_and_upgrade(&mem).await?;
        println!("✨ Discovered & Evaluated {} models across pipeline stages:", registry.discovered_count);
        for (stage, model_id) in &registry.active_models {
            println!("   • {:<22} => {}", stage, model_id);
        }
        println!("💾 Active registry saved to {}", args.storage_dir.join("hf_music_models_registry.json").display());
        return Ok(());
    }

    // 1b2. Auto-Provision Free Local Ollama Models (+ optional free open-weight music model)
    if args.auto_provision {
        println!("⚡ Auto-Provisioning Free Local Ollama & Open-Weight Models (Dynamic Available Memory Law)...");
        let mem = music_fusion::memory::SystemMemory::detect_live();
        mem.print_telemetry();
        let mgr = music_fusion::OllamaLifecycleManager::new(&args.ollama_host);
        let snap = mgr.auto_provision_free_models(&mem, true, true).await?;
        println!("🦙 Ollama ({}): {}", snap.endpoint, snap.message);
        for item in &snap.planned_models {
            println!(
                "   • [{}] {}: {} ({:.0}%)",
                item.status_text, item.role, item.model, item.progress_pct
            );
        }
        let rec_music = music_fusion::HfModelDiscoveryEngine::recommend_free_local_music_model(
            &mem,
            args.commercial_only,
        );
        let models_dir = music_fusion::default_models_cache_dir();
        if !rec_music.starts_with("InternalPureRust/")
            && !music_fusion::is_hf_repo_cached(&rec_music, &models_dir)
        {
            println!(
                "🎵 Provisioning free open-weight local music model '{}' into {}...",
                rec_music,
                models_dir.display()
            );
            let bridge = music_pipeline::python_bridge::UvBridge::new();
            match bridge.pull_hf_checkpoint(&std::path::PathBuf::from(".venv"), &rec_music, 1800).await {
                Ok(p) => println!("✅ Cached '{}' at {}", rec_music, p.display()),
                Err(e) => println!("⚠️  Deferred open-weight music download ({}): {}", rec_music, e),
            }
        } else {
            println!("🎵 Free open-weight local music engine ready: {}", rec_music);
        }
        if !args.create_hit && !args.create_reggae_anthem && !args.serve {
            return Ok(());
        }
    }

    // 1c. Pull open-weight Hugging Face synthesis or Nimble decision checkpoint into HF_HOME
    if let Some(repo) = args.pull_model.as_ref().or(args.pull_decision_model.as_ref()) {
        let entry = music_fusion::hf_model_discovery::HfModelDiscoveryEngine::resolve_model_entry(repo);
        let resolved_id = entry
            .as_ref()
            .map(|e| e.id.clone())
            .unwrap_or_else(|| repo.trim().to_string());
        if args.commercial_only {
            if let Some(ref e) = entry {
                if !e.commercial_allowed {
                    anyhow::bail!(
                        "Checkpoint '{}' ({}) is non-commercial and blocked by --commercial-only.",
                        e.id,
                        e.license_tier.as_str()
                    );
                }
            }
        }
        println!("📥 Downloading open-weight HF snapshot '{}' into HF_HOME...", resolved_id);
        let bridge = music_pipeline::python_bridge::UvBridge::new();
        let snap_dir = bridge
            .pull_hf_checkpoint(&std::path::PathBuf::from(".venv"), &resolved_id, 1800)
            .await?;
        println!("✅ Cached '{}' at {}", resolved_id, snap_dir.display());
        if !args.create_hit && !args.create_reggae_anthem && !args.serve {
            return Ok(());
        }
    }

    // 2. Flagship Roots Reggae Anthem CLI command
    if args.create_reggae_anthem {
        println!("🇯🇲 Generating 1977 Roots Reggae 'One Love' Anthem...");
        let song_id = args.song_id.as_deref().unwrap_or("roots_reggae_anthem");
        let state = presets::flagship_reggae_anthem_state_with_id(
            Some(song_id),
            args.bpm,
            args.key.as_deref(),
            args.pure_rust,
        );
        let result = runner.execute_song(state).await?;
        println!("✨ Completed Anthem generation: song_id={}, version={}", result.song_id, result.version);
        if let Some(master) = result.stem_paths.get("final_master") {
            println!("🔊 Final Master: {}", master.display());
        }
        if args.open_ui && !browser::should_suppress_browser(args.no_browser, args.mcp) {
            let url = format!("http://{}:{}/?song_id={}", args.host, args.port, result.song_id);
            browser::open_browser_raw(&url)?;
        }
        return Ok(());
    }

    // 3. Universal Multi-Genre Hit CLI command
    if args.create_hit {
        println!("🎵 Generating Universal Multi-Genre Hit...");
        let state = presets::create_hit_state(&args)?;
        let result = runner.execute_song(state).await?;
        println!(
            "✨ Completed Hit generation: genre={}, song_id={}, version={}, model={:?}",
            result.genre, result.song_id, result.version, result.selected_model
        );
        if !result.decision_traces.is_empty() {
            println!("🧠 Decision Audit ({} gates recorded):", result.decision_traces.len());
            for tr in &result.decision_traces {
                println!(
                    "   • [{}] -> {} ({:.1}% conf, {}, hitl={})",
                    tr.gate_name,
                    tr.selected_choice,
                    tr.confidence * 100.0,
                    tr.backend_used,
                    tr.hitl_gate_triggered
                );
            }
        }
        if let Some(master) = result.stem_paths.get("final_master") {
            println!("🔊 Final Master: {}", master.display());
        }
        if args.open_ui && !browser::should_suppress_browser(args.no_browser, args.mcp) {
            let url = format!("http://{}:{}/?song_id={}", args.host, args.port, result.song_id);
            browser::open_browser_raw(&url)?;
        }
        return Ok(());
    }

    // 4. Prompt-based song iteration CLI command with ParameterTweaks
    if let Some(instructions) = &args.iterate {
        let song_id = args.song_id.as_deref().unwrap_or("roots_reggae_anthem");
        let version = args.version.unwrap_or(1);
        println!("🔄 Iterating song {} (v{}) with instructions: '{}'", song_id, version, instructions);

        let tweaks = music_fusion::iteration_panel::ParameterTweaks {
            bpm: args.bpm,
            key_signature: args.key.clone(),
            ..Default::default()
        };

        let result = runner.iterate_song_with_tweaks(song_id, version, Some(instructions), Some(tweaks)).await?;
        println!(
            "✨ Completed Iteration: song_id={}, new version={} (BPM: {}, Key: {})",
            result.song_id, result.version, result.bpm, result.key_signature
        );
        if let Some(master) = result.stem_paths.get("final_master") {
            println!("🔊 Final Master: {}", master.display());
        }
        if args.open_ui && !browser::should_suppress_browser(args.no_browser, args.mcp) {
            let url = format!("http://{}:{}/?song_id={}", args.host, args.port, result.song_id);
            browser::open_browser_raw(&url)?;
        }
        return Ok(());
    }

    // 5. Query Iteration Co-Pilot LLM CLI command
    if args.assist_iteration {
        let song_id = args.song_id.as_deref().unwrap_or("roots_reggae_anthem");
        let version = args.version.unwrap_or(1);
        println!("🤖 Invoking Iteration Co-Pilot for song {} (v{})...", song_id, version);
        let state = runner.checkpointer().load_checkpoint(song_id, version).await?;
        println!("📊 Telemetry: peak={} dBFS, RMS={} dBFS, clipping={}",
            state.telemetry.peak_dbfs, state.telemetry.rms_dbfs, state.telemetry.clipping);

        let mem = music_fusion::memory::SystemMemory::detect_live();
        let panel = music_fusion::iteration_panel::IterationFusionPanel::new_auto_configured(&mem).await;
        let resp = panel.assist_song_iteration(&state, None).await
            .unwrap_or_else(|_| panel.offline_fallback_assist(&state));

        println!("🧐 Critique: {}", resp.critique);
        println!("💡 Suggested Next Iterations (Model: {}):", resp.copilot_model);
        for (i, sug) in resp.suggested_next_iterations.iter().enumerate() {
            println!("   {}. {}", i + 1, sug);
        }
        return Ok(());
    }

    // 6. Single stem regeneration
    if let Some(stem) = &args.regenerate_stem {
        let song_id = args.song_id.as_deref().unwrap_or("roots_reggae_anthem");
        let version = args.version.unwrap_or(1);
        println!("🎛️ Regenerating stem '{}' for song {} (v{})...", stem, song_id, version);
        let result = runner.regenerate_stem(song_id, version, stem).await?;
        println!("✨ Completed stem regeneration: song_id={}, version={}", result.song_id, result.version);
        return Ok(());
    }

    // 7. Track mastering
    if args.master {
        let song_id = args.song_id.as_deref().unwrap_or("roots_reggae_anthem");
        let version = args.version.unwrap_or(1);
        println!("🎚️ Mastering track for song {} (v{})...", song_id, version);
        let result = runner.master_track(song_id, version).await?;
        println!("✨ Completed mastering: song_id={}, version={}", result.song_id, result.version);
        return Ok(());
    }

    // 8. Default mode or --serve: Launch Tokio HTTP REST Server + ChatGPT-like Web Studio UI
    // Dynamic port selection: scans 5050..=5070 (or args.port..=(args.port + 20)) and falls back to OS-assigned port if busy
    let end_port = args.port.saturating_add(20);
    let bound_port = rest_server::start_rest_server_with_host(
        runner,
        args.storage_dir.clone(),
        &args.host,
        args.port,
        end_port,
        args.ollama_host.clone(),
    ).await?;

    let browser_host = if args.host == "0.0.0.0" || args.host == "::" {
        "127.0.0.1"
    } else {
        args.host.as_str()
    };
    let url = format!("http://{}:{}/", browser_host, bound_port);
    if bound_port != args.port {
        println!(
            "⚠️  Port {} was in use — automatically switched to free port {}",
            args.port, bound_port
        );
    }
    println!("🌐 Web Studio server running at {}", url);
    println!("🎵 Press Ctrl+C to terminate server.");

    let suppress_browser = browser::should_suppress_browser(args.no_browser, args.mcp);
    browser::spawn_browser_delayed(url, 500, suppress_browser);

    tokio::signal::ctrl_c().await?;
    println!("\n👋 Web Studio server shutting down gracefully.");
    Ok(())
}
