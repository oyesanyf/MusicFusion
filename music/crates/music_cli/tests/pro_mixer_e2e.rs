//! End-to-End integration tests for Natural-Language Song Generation,
//! 9-Channel Pro DAW Mixer, Dedicated Vocal Sculpting, Live Overdub Upload,
//! On-Demand Source Separation, Auto-Fix AI Mix, Real Colored Waveforms,
//! Mastering Profile Overrides, and Path-Traversal Security.

use std::sync::Arc;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{json, Value};
use tower::ServiceExt;

use music_cli::rest_server::{create_router, AppState};
use music_dsp::tape_mastering::BRICKWALL_CEILING;
use music_dsp::wav::{AudioBuffer, WavBitDepth};
use music_pipeline::runner::{PipelineConfig, PipelineRunner};

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

async fn post_json(app: &axum::Router, uri: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 16 * 1024 * 1024).await.unwrap();
    let json_val: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({"raw": String::from_utf8_lossy(&bytes)}));
    (status, json_val)
}

async fn get_bytes(app: &axum::Router, uri: &str) -> (StatusCode, Vec<u8>) {
    let req = Request::builder()
        .method("GET")
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 32 * 1024 * 1024).await.unwrap();
    (status, bytes.to_vec())
}

#[tokio::test]
async fn test_e2e_nl_prompt_pro_mixer_vocal_sculpt_overdub_separation_and_automix() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = PipelineConfig::new()
        .with_storage_dir(tmp.path())
        .with_pure_rust_mode(true)
        .with_max_duration(2.5);
    let runner = Arc::new(PipelineRunner::new(cfg).unwrap());
    let state = AppState::new(runner, tmp.path().to_path_buf(), 5050, "http://127.0.0.1:11434".to_string());
    let app = create_router(state);

    // 1. Natural Language Song Creation (BPM=128, Key=F# Minor, Synthpop, Dreamy Female Vocals)
    let (st, created) = post_json(
        &app,
        "/api/songs/create",
        json!({
            "prompt": "Make an upbeat 128 BPM synthpop anthem in F# minor with dreamy female vocals, shimmering arpeggios, heavy bass, and clean modern radio mix",
            "explicit_genre": false,
            "explicit_bpm": false,
            "explicit_key": false,
            "pure_rust": true
        }),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "create failed: {}", created);
    let song_id = created["song_id"].as_str().unwrap().to_string();
    assert_eq!(created["bpm"].as_u64(), Some(128));
    assert_eq!(created["key_signature"].as_str(), Some("F# Minor"));
    assert!(created["genre"].as_str().unwrap_or("").to_ascii_lowercase().contains("pop"));

    // Verify playable 48 kHz master WAV with real non-silent audio & zero clipping
    let (w_st, v1_wav_bytes) = get_bytes(&app, &format!("/api/songs/{}/versions/1/audio/final_master", song_id)).await;
    assert_eq!(w_st, StatusCode::OK);
    let v1_buf = AudioBuffer::from_wav_bytes(&v1_wav_bytes).unwrap();
    assert_eq!(v1_buf.sample_rate, 48_000);
    assert!(v1_buf.rms_level() > 0.02, "v1 master must be audible");
    assert!(v1_buf.peak_level() <= BRICKWALL_CEILING + 0.002, "v1 master must not clip");

    // 2. Real PCM OpenDJ 3-band stem-colored waveform extraction
    let (wf_st, wf_bytes) = get_bytes(&app, &format!("/api/songs/{}/versions/1/waveform/final_master?bars=100", song_id)).await;
    assert_eq!(wf_st, StatusCode::OK);
    let wf: Value = serde_json::from_slice(&wf_bytes).unwrap();
    assert_eq!(wf["bars"].as_array().unwrap().len(), 100);
    let corr = wf["phase_correlation"].as_f64().unwrap();
    assert!((-1.0..=1.0).contains(&corr));

    // 3. Channel 9 Live Human Recording Overdub Upload (real 48 kHz WAV)
    let mut live_take = AudioBuffer::new(48_000, 1, 1.5);
    for i in 0..live_take.frame_count() {
        live_take.samples[i] = (2.0 * std::f32::consts::PI * 330.0 * (i as f32 / 48_000.0)).sin() * 0.4;
    }
    let live_b64 = encode_base64(&live_take.to_wav_bytes_with_format(WavBitDepth::Pcm16));
    let (lr_st, lr_resp) = post_json(
        &app,
        &format!("/api/songs/{}/versions/1/live-recording", song_id),
        json!({ "wav_base64": live_b64, "normalize": true }),
    )
    .await;
    assert_eq!(lr_st, StatusCode::OK, "live recording upload failed: {}", lr_resp);
    assert_eq!(lr_resp["stem"].as_str(), Some("live_recording"));

    // Verify live_recording streams cleanly
    let (ls_st, ls_bytes) = get_bytes(&app, &format!("/api/songs/{}/versions/1/audio/live_recording", song_id)).await;
    assert_eq!(ls_st, StatusCode::OK);
    assert!(ls_bytes.len() > 1000);

    // 4. Full 9-Channel Pro DAW Mix + Vocal Sculpting + Master Bus Bounce (v1 -> v2)
    let (mix_st, mix_resp) = post_json(
        &app,
        "/api/songs/mix",
        json!({
            "song_id": song_id,
            "from_version": 1,
            "channels": {
                "vocals": {
                    "gain_db": 3.0,
                    "pan": 0.0,
                    "eq_low_mid_db": -3.0,
                    "eq_presence_db": 2.5,
                    "hpf_hz": 95.0,
                    "comp_threshold_db": -18.0,
                    "comp_ratio": 4.0,
                    "delay_send": 0.25,
                    "delay_division": "3/8",
                    "reverb_send": 0.24
                },
                "guitar": {
                    "gain_db": -1.5,
                    "pan": -0.35,
                    "color_fx_amount": -0.45,
                    "color_fx_mode": "filter"
                },
                "ambience_fx": {
                    "phase_invert": true,
                    "stereo_width": 1.5
                },
                "live_recording": {
                    "gain_db": 1.0,
                    "pan": 0.15,
                    "hpf_hz": 85.0,
                    "reverb_send": 0.20
                }
            },
            "vocal_sculpt": {
                "pitch_shift_semitones": 2.0,
                "formant_shift": 0.25,
                "rasp_intensity": 0.2,
                "de_esser_db": 6.0,
                "presence_boost_db": 3.0,
                "air_shelf_db": 2.0,
                "comp_depth": 0.65,
                "harmony_level": 0.6,
                "harmony_spread": 1.5,
                "sidechain_duck_db": 4.5,
                "archetype_override": "soulful_rnb_soprano",
                "reverb_room_blend": 0.28
            },
            "master_bus": {
                "master_gain_db": 0.5,
                "mud_cut_db": -2.4,
                "harsh_tame_db": -1.8,
                "air_boost_db": 1.5,
                "bus_comp_threshold_db": -14.0,
                "bus_comp_ratio": 3.0,
                "tape_drive": 0.65,
                "stereo_width": 1.25,
                "sub_mono_hz": 120.0,
                "target_lufs": -13.0,
                "mastering_profile": "ModernPunchyPop",
                "mono_sum_check": false
            }
        }),
    )
    .await;
    assert_eq!(mix_st, StatusCode::OK, "mix bounce failed: {}", mix_resp);
    assert_eq!(mix_resp["to_version"].as_u64(), Some(2));

    let (w2_st, v2_wav_bytes) = get_bytes(&app, &format!("/api/songs/{}/versions/2/audio/final_master", song_id)).await;
    assert_eq!(w2_st, StatusCode::OK);
    let v2_buf = AudioBuffer::from_wav_bytes(&v2_wav_bytes).unwrap();
    assert!(v2_buf.rms_level() > 0.02);
    assert!(v2_buf.peak_level() <= BRICKWALL_CEILING + 0.002);
    // Ensure bounced mix genuinely differs from v1
    let diff: f32 = v1_buf
        .samples
        .iter()
        .zip(&v2_buf.samples)
        .take(20_000)
        .map(|(a, b)| (a - b).abs())
        .sum();
    assert!(diff > 10.0, "v2 custom mix must differ meaningfully from v1");

    // 5. On-Demand Source Separation of baked stereo master into 8 stems
    let (sep_st, sep_resp) = post_json(
        &app,
        "/api/songs/separate-stems",
        json!({ "song_id": song_id, "version": 2, "prefer_neural": false }),
    )
    .await;
    assert_eq!(sep_st, StatusCode::OK, "separation failed: {}", sep_resp);
    assert!(sep_resp["separated_stems"].as_array().unwrap().len() >= 8);

    // 6. One-Click Auto-Fix AI Mix (Spectral Mud, Harshness, Phase, Vocal Balance) + Bounce
    let (am_st, am_resp) = post_json(
        &app,
        "/api/songs/auto-mix",
        json!({ "song_id": song_id, "version": 2, "apply_bounce": true }),
    )
    .await;
    assert_eq!(am_st, StatusCode::OK, "auto-mix failed: {}", am_resp);
    assert_eq!(am_resp["bounced_version"].as_u64(), Some(3));
    assert!(!am_resp["fixes_applied"].as_array().unwrap().is_empty());

    // 7. Mastering profile override on /api/songs/master
    let (ms_st, ms_resp) = post_json(
        &app,
        "/api/songs/master",
        json!({ "song_id": song_id, "version": 3, "profile": "ClubEdmSubHeavy" }),
    )
    .await;
    assert_eq!(ms_st, StatusCode::OK, "master failed: {}", ms_resp);
    assert_eq!(ms_resp["mastering_profile"].as_str(), Some("ClubEdmSubHeavy"));

    // 8. Static WebUI serves index.html, app.js, styles.css, and pro_mixer.js cleanly
    for asset in ["/", "/styles.css", "/app.js", "/pro_mixer.js"] {
        let (a_st, a_bytes) = get_bytes(&app, asset).await;
        assert_eq!(a_st, StatusCode::OK, "Asset {} failed", asset);
        assert!(a_bytes.len() > 200);
    }

    // 9. Path traversal rejection on new endpoints
    let (bad_st, _) = post_json(
        &app,
        "/api/songs/auto-mix",
        json!({ "song_id": "../etc/passwd", "version": 1 }),
    )
    .await;
    assert_eq!(bad_st, StatusCode::BAD_REQUEST);
}
