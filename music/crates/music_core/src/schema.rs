use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Canonical 8 AI mixer channel IDs used by the interactive WebAudio & 48 kHz DSP console.
pub const CANONICAL_MIXER_STEMS: [&str; 8] = [
    "vocals",
    "backing_harmonies",
    "drums",
    "bass",
    "guitar",
    "keys_synths",
    "percussion_fills",
    "ambience_fx",
];

/// Full 9-channel studio console roster including Channel 9 Live Human Mic / Overdub Stem.
pub const ALL_MIXER_STEMS: [&str; 9] = [
    "vocals",
    "backing_harmonies",
    "drums",
    "bass",
    "guitar",
    "keys_synths",
    "percussion_fills",
    "ambience_fx",
    "live_recording",
];

/// Calibrated output record from a local Nimble typed decision gate (`sum(probabilities) == 1.0`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TypedDecisionTrace {
    pub gate_name: String,
    pub schema_kind: String,
    pub backend_used: String,
    pub selected_choice: String,
    #[serde(default)]
    pub probabilities: Vec<(String, f32)>,
    pub confidence: f32,
    pub entropy: f32,
    pub hitl_gate_triggered: bool,
    pub latency_ms: u64,
    pub license_tier: String,
}

/// Full DAW + OpenDJ studio channel strip configuration for a single audio stem.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StemChannelStrip {
    /// Gain fader in dB (-24.0 to +6.0 dB, default 0.0)
    #[serde(default)]
    pub gain_db: f32,
    /// Stereo pan position (-1.0 full Left to +1.0 full Right, default 0.0)
    #[serde(default)]
    pub pan: f32,
    /// Channel mute state
    #[serde(default)]
    pub mute: bool,
    /// Channel solo state (if any channel has solo=true, only soloed non-muted channels sum to master)
    #[serde(default)]
    pub solo: bool,
    /// 100 Hz Low-Shelf EQ gain (-12.0 to +12.0 dB)
    #[serde(default)]
    pub eq_low_db: f32,
    /// 280 Hz Low-Mid Mud Carve Peaking EQ gain (-12.0 to +12.0 dB)
    #[serde(default)]
    pub eq_low_mid_db: f32,
    /// 1.0 kHz Peaking Mid EQ gain (-12.0 to +12.0 dB)
    #[serde(default)]
    pub eq_mid_db: f32,
    /// 3.5 kHz Presence / De-Harsh Peaking EQ gain (-12.0 to +12.0 dB)
    #[serde(default)]
    pub eq_presence_db: f32,
    /// 10.0 kHz High-Shelf / Air EQ gain (-12.0 to +12.0 dB)
    #[serde(default)]
    pub eq_high_db: f32,
    /// High-pass rumble filter cutoff frequency in Hz (20.0 = bypass .. 500.0 Hz)
    #[serde(default = "default_hpf_hz")]
    pub hpf_hz: f32,
    /// OpenDJ-inspired bipolar Color FX knob (-1.0 LPF sweep .. 0.0 neutral .. +1.0 HPF/FX)
    #[serde(default)]
    pub color_fx_amount: f32,
    /// Color FX algorithm: "filter", "dub_echo", "space", "crush", "noise_sweep"
    #[serde(default = "default_color_fx_mode")]
    pub color_fx_mode: String,
    /// Per-channel dynamics compressor threshold in dBFS (-40.0 to 0.0)
    #[serde(default = "default_comp_threshold_db")]
    pub comp_threshold_db: f32,
    /// Per-channel dynamics compressor ratio (1.0 = bypass .. 20.0)
    #[serde(default = "default_comp_ratio")]
    pub comp_ratio: f32,
    /// Compressor attack time in ms (1.0 to 100.0)
    #[serde(default = "default_comp_attack_ms")]
    pub comp_attack_ms: f32,
    /// Compressor release time in ms (20.0 to 800.0)
    #[serde(default = "default_comp_release_ms")]
    pub comp_release_ms: f32,
    /// Compressor makeup gain in dB (-6.0 to +18.0)
    #[serde(default)]
    pub comp_makeup_db: f32,
    /// Beat-locked stereo delay send amount (0.0 to 1.0)
    #[serde(default)]
    pub delay_send: f32,
    /// Rhythmic delay division synced to song BPM ("1/8", "1/4", "3/8", "1/2", "1/1")
    #[serde(default = "default_delay_division")]
    pub delay_division: String,
    /// Stereo delay feedback (0.0 to 0.85)
    #[serde(default = "default_delay_feedback")]
    pub delay_feedback: f32,
    /// Wet plate/studio reverb send amount (0.0 to 1.0)
    #[serde(default = "default_reverb_send")]
    pub reverb_send: f32,
    /// Per-channel Mid/Side stereo width (0.0 mono .. 1.0 natural .. 2.0 extra wide)
    #[serde(default = "default_channel_stereo_width")]
    pub stereo_width: f32,
    /// 180-degree polarity/phase invert switch to eliminate phase cancellation
    #[serde(default)]
    pub phase_invert: bool,
}

fn default_reverb_send() -> f32 {
    0.12
}

fn default_hpf_hz() -> f32 {
    20.0
}

fn default_color_fx_mode() -> String {
    "filter".to_string()
}

fn default_comp_threshold_db() -> f32 {
    -14.0
}

fn default_comp_ratio() -> f32 {
    1.0
}

fn default_comp_attack_ms() -> f32 {
    12.0
}

fn default_comp_release_ms() -> f32 {
    140.0
}

fn default_delay_division() -> String {
    "1/4".to_string()
}

fn default_delay_feedback() -> f32 {
    0.32
}

fn default_channel_stereo_width() -> f32 {
    1.0
}

impl Default for StemChannelStrip {
    fn default() -> Self {
        Self {
            gain_db: 0.0,
            pan: 0.0,
            mute: false,
            solo: false,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_presence_db: 0.0,
            eq_high_db: 0.0,
            hpf_hz: default_hpf_hz(),
            color_fx_amount: 0.0,
            color_fx_mode: default_color_fx_mode(),
            comp_threshold_db: default_comp_threshold_db(),
            comp_ratio: default_comp_ratio(),
            comp_attack_ms: default_comp_attack_ms(),
            comp_release_ms: default_comp_release_ms(),
            comp_makeup_db: 0.0,
            delay_send: 0.0,
            delay_division: default_delay_division(),
            delay_feedback: default_delay_feedback(),
            reverb_send: default_reverb_send(),
            stereo_width: default_channel_stereo_width(),
            phase_invert: false,
        }
    }
}

impl StemChannelStrip {
    /// Returns a sanitized clone with finite clamped DSP bounds.
    pub fn sanitized(&self) -> Self {
        let clamp_finite = |v: f32, min: f32, max: f32, fallback: f32| -> f32 {
            if v.is_finite() {
                v.clamp(min, max)
            } else {
                fallback
            }
        };
        let mode = match self.color_fx_mode.to_ascii_lowercase().trim() {
            "dub_echo" | "echo" => "dub_echo",
            "space" | "reverb" => "space",
            "crush" | "tape_crush" | "lofi" => "crush",
            "noise_sweep" | "noise" => "noise_sweep",
            _ => "filter",
        };
        let div = match self.delay_division.trim() {
            "1/8" | "1/4" | "3/8" | "1/2" | "1/1" => self.delay_division.trim(),
            _ => "1/4",
        };
        Self {
            gain_db: clamp_finite(self.gain_db, -24.0, 6.0, 0.0),
            pan: clamp_finite(self.pan, -1.0, 1.0, 0.0),
            mute: self.mute,
            solo: self.solo,
            eq_low_db: clamp_finite(self.eq_low_db, -12.0, 12.0, 0.0),
            eq_low_mid_db: clamp_finite(self.eq_low_mid_db, -12.0, 12.0, 0.0),
            eq_mid_db: clamp_finite(self.eq_mid_db, -12.0, 12.0, 0.0),
            eq_presence_db: clamp_finite(self.eq_presence_db, -12.0, 12.0, 0.0),
            eq_high_db: clamp_finite(self.eq_high_db, -12.0, 12.0, 0.0),
            hpf_hz: clamp_finite(self.hpf_hz, 20.0, 500.0, 20.0),
            color_fx_amount: clamp_finite(self.color_fx_amount, -1.0, 1.0, 0.0),
            color_fx_mode: mode.to_string(),
            comp_threshold_db: clamp_finite(self.comp_threshold_db, -40.0, 0.0, -14.0),
            comp_ratio: clamp_finite(self.comp_ratio, 1.0, 20.0, 1.0),
            comp_attack_ms: clamp_finite(self.comp_attack_ms, 1.0, 100.0, 12.0),
            comp_release_ms: clamp_finite(self.comp_release_ms, 20.0, 800.0, 140.0),
            comp_makeup_db: clamp_finite(self.comp_makeup_db, -6.0, 18.0, 0.0),
            delay_send: clamp_finite(self.delay_send, 0.0, 1.0, 0.0),
            delay_division: div.to_string(),
            delay_feedback: clamp_finite(self.delay_feedback, 0.0, 0.85, 0.32),
            reverb_send: clamp_finite(self.reverb_send, 0.0, 1.0, 0.12),
            stereo_width: clamp_finite(self.stereo_width, 0.0, 2.0, 1.0),
            phase_invert: self.phase_invert,
        }
    }

    /// Studio defaults for Channel 9 Live Human Mic / Overdub Recording.
    pub fn default_live_recording_channel() -> Self {
        Self {
            gain_db: 0.5,
            pan: 0.0,
            hpf_hz: 80.0,
            eq_low_mid_db: -1.0,
            eq_presence_db: 1.5,
            comp_threshold_db: -16.0,
            comp_ratio: 3.0,
            comp_attack_ms: 8.0,
            comp_release_ms: 120.0,
            comp_makeup_db: 1.5,
            reverb_send: 0.16,
            ..Default::default()
        }
    }

    /// Creates default studio mixer strips across all 8 canonical stems.
    pub fn default_studio_channels() -> HashMap<String, StemChannelStrip> {
        let mut map = HashMap::with_capacity(CANONICAL_MIXER_STEMS.len());
        map.insert(
            "vocals".to_string(),
            StemChannelStrip {
                gain_db: 1.5,
                pan: 0.0,
                hpf_hz: 85.0,
                eq_low_mid_db: -1.2,
                eq_presence_db: 1.8,
                comp_threshold_db: -16.0,
                comp_ratio: 1.0,
                comp_attack_ms: 8.0,
                comp_release_ms: 120.0,
                comp_makeup_db: 0.0,
                reverb_send: 0.18,
                ..Default::default()
            },
        );
        map.insert(
            "backing_harmonies".to_string(),
            StemChannelStrip {
                gain_db: -1.0,
                pan: 0.0,
                hpf_hz: 120.0,
                eq_low_mid_db: -1.5,
                comp_threshold_db: -18.0,
                comp_ratio: 1.0,
                stereo_width: 1.35,
                reverb_send: 0.25,
                ..Default::default()
            },
        );
        map.insert(
            "drums".to_string(),
            StemChannelStrip {
                gain_db: 0.5,
                pan: 0.0,
                hpf_hz: 20.0,
                comp_threshold_db: -14.0,
                comp_ratio: 1.0,
                comp_attack_ms: 14.0,
                comp_release_ms: 100.0,
                comp_makeup_db: 0.0,
                reverb_send: 0.10,
                ..Default::default()
            },
        );
        map.insert(
            "bass".to_string(),
            StemChannelStrip {
                gain_db: 1.8,
                pan: 0.0,
                hpf_hz: 20.0,
                comp_threshold_db: -15.0,
                comp_ratio: 1.0,
                comp_attack_ms: 10.0,
                comp_release_ms: 130.0,
                comp_makeup_db: 0.0,
                stereo_width: 1.0,
                reverb_send: 0.02,
                ..Default::default()
            },
        );
        map.insert(
            "guitar".to_string(),
            StemChannelStrip {
                gain_db: 1.2,
                pan: -0.22,
                hpf_hz: 110.0,
                eq_low_mid_db: -1.0,
                comp_threshold_db: -16.0,
                comp_ratio: 1.0,
                reverb_send: 0.16,
                ..Default::default()
            },
        );
        map.insert(
            "keys_synths".to_string(),
            StemChannelStrip {
                gain_db: -1.5,
                pan: 0.24,
                hpf_hz: 110.0,
                eq_low_mid_db: -1.5,
                stereo_width: 1.15,
                reverb_send: 0.20,
                ..Default::default()
            },
        );
        map.insert(
            "percussion_fills".to_string(),
            StemChannelStrip {
                gain_db: 0.0,
                pan: 0.30,
                hpf_hz: 160.0,
                reverb_send: 0.14,
                ..Default::default()
            },
        );
        map.insert(
            "ambience_fx".to_string(),
            StemChannelStrip {
                gain_db: -3.0,
                pan: -0.25,
                hpf_hz: 180.0,
                stereo_width: 1.40,
                reverb_send: 0.30,
                ..Default::default()
            },
        );
        map
    }
}

/// Dedicated studio Vocal Sculpting Console configuration.
/// Gives the user fine-grained control over every aspect of AI & live vocals.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VocalSculptConfig {
    /// Time-preserving vocal pitch shift in semitones (-12.0 to +12.0)
    #[serde(default)]
    pub pitch_shift_semitones: f32,
    /// Vocal tract formant shift (-1.0 deeper/darker .. 0.0 natural .. +1.0 lighter/brighter)
    #[serde(default)]
    pub formant_shift: f32,
    /// Vocal fold rasp / tube grit saturation (0.0 to 1.0)
    #[serde(default = "default_vocal_rasp")]
    pub rasp_intensity: f32,
    /// Dynamic split-band 5.5-8.5 kHz De-Esser sibilance reduction in dB (0.0 to 12.0)
    #[serde(default = "default_de_esser_db")]
    pub de_esser_db: f32,
    /// 3.2 kHz vocal clarity / forward presence boost (-6.0 to +10.0 dB)
    #[serde(default = "default_vocal_presence_db")]
    pub presence_boost_db: f32,
    /// 10.5 kHz silky vocal air shelf (-6.0 to +10.0 dB)
    #[serde(default = "default_vocal_air_db")]
    pub air_shelf_db: f32,
    /// Vocal optical/FET leveler compression depth (0.0 to 1.0)
    #[serde(default = "default_vocal_comp_depth")]
    pub comp_depth: f32,
    /// Backing harmony / choir blend level (0.0 to 1.0)
    #[serde(default = "default_harmony_level")]
    pub harmony_level: f32,
    /// Stereo spread of backing vocal harmonies (0.0 mono .. 2.0 wide choir)
    #[serde(default = "default_harmony_spread")]
    pub harmony_spread: f32,
    /// Vocal-priority sidechain ducking depth applied to instruments in dB (0.0 to 9.0)
    #[serde(default = "default_sidechain_duck_db")]
    pub sidechain_duck_db: f32,
    /// Optional explicit vocal archetype override ("auto", "jamaican_tenor", "soulful_rnb_soprano",
    /// "gritty_rock_baritone", "warm_acoustic_crooner", "operatic_choral", "rap_cadence")
    #[serde(default)]
    pub archetype_override: Option<String>,
    /// Shared acoustic studio room blend aligning AI vocals and live human recordings (0.0 to 1.0)
    #[serde(default = "default_reverb_room_blend")]
    pub reverb_room_blend: f32,
}

fn default_vocal_rasp() -> f32 { 0.35 }
fn default_de_esser_db() -> f32 { 3.0 }
fn default_vocal_presence_db() -> f32 { 2.0 }
fn default_vocal_air_db() -> f32 { 1.2 }
fn default_vocal_comp_depth() -> f32 { 0.45 }
fn default_harmony_level() -> f32 { 0.45 }
fn default_harmony_spread() -> f32 { 1.25 }
fn default_sidechain_duck_db() -> f32 { 2.6 }
fn default_reverb_room_blend() -> f32 { 0.22 }

impl Default for VocalSculptConfig {
    fn default() -> Self {
        Self {
            pitch_shift_semitones: 0.0,
            formant_shift: 0.0,
            rasp_intensity: default_vocal_rasp(),
            de_esser_db: default_de_esser_db(),
            presence_boost_db: default_vocal_presence_db(),
            air_shelf_db: default_vocal_air_db(),
            comp_depth: default_vocal_comp_depth(),
            harmony_level: default_harmony_level(),
            harmony_spread: default_harmony_spread(),
            sidechain_duck_db: default_sidechain_duck_db(),
            archetype_override: None,
            reverb_room_blend: default_reverb_room_blend(),
        }
    }
}

impl VocalSculptConfig {
    pub fn sanitized(&self) -> Self {
        let cf = |v: f32, lo: f32, hi: f32, fb: f32| if v.is_finite() { v.clamp(lo, hi) } else { fb };
        let arch = self.archetype_override.as_deref().map(str::trim).filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("auto")).map(str::to_string);
        Self {
            pitch_shift_semitones: cf(self.pitch_shift_semitones, -12.0, 12.0, 0.0),
            formant_shift: cf(self.formant_shift, -1.0, 1.0, 0.0),
            rasp_intensity: cf(self.rasp_intensity, 0.0, 1.0, 0.35),
            de_esser_db: cf(self.de_esser_db, 0.0, 12.0, 3.0),
            presence_boost_db: cf(self.presence_boost_db, -6.0, 10.0, 2.0),
            air_shelf_db: cf(self.air_shelf_db, -6.0, 10.0, 1.2),
            comp_depth: cf(self.comp_depth, 0.0, 1.0, 0.45),
            harmony_level: cf(self.harmony_level, 0.0, 1.0, 0.45),
            harmony_spread: cf(self.harmony_spread, 0.0, 2.0, 1.25),
            sidechain_duck_db: cf(self.sidechain_duck_db, 0.0, 9.0, 2.6),
            archetype_override: arch,
            reverb_room_blend: cf(self.reverb_room_blend, 0.0, 1.0, 0.22),
        }
    }
}

/// Master Bus Mastering Chain, Stereo Phase Hygiene & Multi-Zone Hardware Output Config.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MasterBusConfig {
    /// Master output trim gain in dB (-18.0 to +6.0)
    #[serde(default)]
    pub master_gain_db: f32,
    /// Master 260 Hz low-mid mud cleanup (-9.0 to +3.0 dB)
    #[serde(default = "default_master_mud_cut")]
    pub mud_cut_db: f32,
    /// Master 6.5 kHz AI harshness de-harsh (-9.0 to +3.0 dB)
    #[serde(default = "default_master_harsh_tame")]
    pub harsh_tame_db: f32,
    /// Master 12 kHz mastering air shelf (-6.0 to +6.0 dB)
    #[serde(default = "default_master_air_boost")]
    pub air_boost_db: f32,
    /// SSL-style Master Bus Glue Compressor threshold (-30.0 to 0.0 dBFS)
    #[serde(default = "default_bus_comp_threshold")]
    pub bus_comp_threshold_db: f32,
    /// Master Bus Glue Compressor ratio (1.0 = bypass .. 10.0)
    #[serde(default = "default_bus_comp_ratio")]
    pub bus_comp_ratio: f32,
    /// Studer A800 2-inch analog tape summing warmth & harmonic drive (0.0 to 1.0)
    #[serde(default = "default_tape_drive")]
    pub tape_drive: f32,
    /// Master stereo width (0.0 mono .. 1.0 normal .. 2.0 wide)
    #[serde(default = "default_master_stereo_width")]
    pub stereo_width: f32,
    /// Sub-bass mono centering crossover frequency in Hz (20.0 .. 250.0 Hz)
    #[serde(default = "default_sub_mono_hz")]
    pub sub_mono_hz: f32,
    /// Target integrated loudness in LUFS (-24.0 to -6.0)
    #[serde(default = "default_master_lufs")]
    pub target_lufs: f32,
    /// Selected mastering profile ("auto", "StuderA800Tape1970s", "ModernPunchyPop",
    /// "ClubEdmSubHeavy", "CinematicOrchestral", "AudiophileJazz")
    #[serde(default = "default_mastering_profile")]
    pub mastering_profile: String,
    /// Mono sum phase-compatibility audition switch
    #[serde(default)]
    pub mono_sum_check: bool,
    /// Hardware Zone 1: Main studio monitor output trim (-24.0 to +6.0 dB)
    #[serde(default)]
    pub main_zone_gain_db: f32,
    /// Hardware Zone 2: Cue / Headphone bus output trim (-24.0 to +6.0 dB)
    #[serde(default)]
    pub cue_zone_gain_db: f32,
    /// Hardware Zone 3: Sub / Booth playback zone trim (-24.0 to +6.0 dB)
    #[serde(default)]
    pub sub_zone_gain_db: f32,
    /// OpenDJ A/B crossfader curve ("equal_power", "linear", "cut")
    #[serde(default = "default_crossfader_curve")]
    pub crossfader_curve: String,
}

fn default_master_mud_cut() -> f32 { -1.2 }
fn default_master_harsh_tame() -> f32 { -0.8 }
fn default_master_air_boost() -> f32 { 0.6 }
fn default_bus_comp_threshold() -> f32 { -12.0 }
fn default_bus_comp_ratio() -> f32 { 2.2 }
fn default_tape_drive() -> f32 { 0.55 }
fn default_master_stereo_width() -> f32 { 1.15 }
fn default_sub_mono_hz() -> f32 { 110.0 }
fn default_master_lufs() -> f32 { -14.0 }
fn default_mastering_profile() -> String { "auto".to_string() }
fn default_crossfader_curve() -> String { "equal_power".to_string() }

impl Default for MasterBusConfig {
    fn default() -> Self {
        Self {
            master_gain_db: 0.0,
            mud_cut_db: default_master_mud_cut(),
            harsh_tame_db: default_master_harsh_tame(),
            air_boost_db: default_master_air_boost(),
            bus_comp_threshold_db: default_bus_comp_threshold(),
            bus_comp_ratio: default_bus_comp_ratio(),
            tape_drive: default_tape_drive(),
            stereo_width: default_master_stereo_width(),
            sub_mono_hz: default_sub_mono_hz(),
            target_lufs: default_master_lufs(),
            mastering_profile: default_mastering_profile(),
            mono_sum_check: false,
            main_zone_gain_db: 0.0,
            cue_zone_gain_db: 0.0,
            sub_zone_gain_db: 0.0,
            crossfader_curve: default_crossfader_curve(),
        }
    }
}

impl MasterBusConfig {
    pub fn sanitized(&self) -> Self {
        let cf = |v: f32, lo: f32, hi: f32, fb: f32| if v.is_finite() { v.clamp(lo, hi) } else { fb };
        let curve = match self.crossfader_curve.to_ascii_lowercase().trim() {
            "linear" => "linear",
            "cut" | "dj_cut" => "cut",
            _ => "equal_power",
        };
        let prof = self.mastering_profile.trim();
        let mastering_profile = if prof.is_empty() { "auto".to_string() } else { prof.to_string() };
        Self {
            master_gain_db: cf(self.master_gain_db, -18.0, 6.0, 0.0),
            mud_cut_db: cf(self.mud_cut_db, -9.0, 3.0, -1.2),
            harsh_tame_db: cf(self.harsh_tame_db, -9.0, 3.0, -0.8),
            air_boost_db: cf(self.air_boost_db, -6.0, 6.0, 0.6),
            bus_comp_threshold_db: cf(self.bus_comp_threshold_db, -30.0, 0.0, -12.0),
            bus_comp_ratio: cf(self.bus_comp_ratio, 1.0, 10.0, 2.2),
            tape_drive: cf(self.tape_drive, 0.0, 1.0, 0.55),
            stereo_width: cf(self.stereo_width, 0.0, 2.0, 1.15),
            sub_mono_hz: cf(self.sub_mono_hz, 20.0, 250.0, 110.0),
            target_lufs: cf(self.target_lufs, -24.0, -6.0, -14.0),
            mastering_profile,
            mono_sum_check: self.mono_sum_check,
            main_zone_gain_db: cf(self.main_zone_gain_db, -24.0, 6.0, 0.0),
            cue_zone_gain_db: cf(self.cue_zone_gain_db, -24.0, 6.0, 0.0),
            sub_zone_gain_db: cf(self.sub_zone_gain_db, -24.0, 6.0, 0.0),
            crossfader_curve: curve.to_string(),
        }
    }
}

/// The 6-stage sequential Hugging Face + Ollama + Nimble open-weight stack for hit song production.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineModelStack {
    /// Stage 0: Multi-model Ollama songwriting, music theory, and arrangement panel
    pub stage0_ollama_panel: Vec<String>,
    pub stage0_judge_model: String,
    pub stage0_writer_model: String,
    /// Stage 0b: Typed single-pass Nimble Decision Engine (100% local open-weight)
    #[serde(default = "default_decision_engine")]
    pub decision_engine: String,
    /// Stage 1: Rapid diffusion groove & song structure foundation
    pub stage1_groove_foundation: String,
    /// Stage 2: Full-song dual-stem synthesis
    pub stage2_yue_semantic: String,
    pub stage2_yue_acoustic: String,
    /// Stage 3: Zero-shot expressive open-weight vocal rendering
    pub stage3_voice_conversion: String,
    /// Stage 4: 4-stem separation & multi-stem isolation
    pub stage4_stem_separator: String,
    pub stage4_solo_regenerator: String,
    pub stage4_style_transfer: String,
    /// Stage 5: 48 kHz studio summing & mastering
    pub stage5_super_resolution: String,
    pub stage5_reference_mastering: String,
}

fn default_decision_engine() -> String {
    "bespokelabs/Bespoke-Nimble-9B".to_string()
}

impl Default for PipelineModelStack {
    fn default() -> Self {
        Self {
            stage0_ollama_panel: vec![
                "qwen2.5:32b".to_string(),
                "gemma4:31b".to_string(),
                "deepseek-r1:32b".to_string(),
            ],
            stage0_judge_model: "bespokelabs/Bespoke-Nimble-9B".to_string(),
            stage0_writer_model: "qwen2.5:14b".to_string(),
            decision_engine: default_decision_engine(),
            stage1_groove_foundation: "ACE-Step/acestep-v15-turbo".to_string(),
            stage2_yue_semantic: "ACE-Step/acestep-v15-turbo".to_string(),
            stage2_yue_acoustic: "m-a-p/YuE2-3B".to_string(),
            stage3_voice_conversion: "Kokoro-82M / F5-TTS".to_string(),
            stage4_stem_separator: "htdemucs".to_string(),
            stage4_solo_regenerator: "stabilityai/stable-audio-open-small".to_string(),
            stage4_style_transfer: "google/magenta-realtime-2".to_string(),
            stage5_super_resolution: "48kHz-Studer-Air-Shelf".to_string(),
            stage5_reference_mastering: "Pure-Rust 48 kHz Analog Tape Master".to_string(),
        }
    }
}

/// Mixing and mastering parameters for all isolated stems and Stage 5 analog mastering.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StemMixConfig {
    pub lead_vocal_db: f32,
    pub gospel_choir_db: f32,
    pub drums_db: f32,
    pub dub_bass_db: f32,
    pub guitar_db: f32,
    pub organ_brass_db: f32,
    /// 0.0 to 1.0: Studer A800 2-inch analog tape saturation & harmonic warmth
    pub analog_tape_warmth: f32,
    /// 0.0 to 1.0: Roland RE-201 Space Echo dub delay feedback & spring reverb wet mix
    pub tape_echo_wet: f32,
    /// Sub-bass weight boost around 55-85 Hz (in dB)
    pub sub_bass_boost_db: f32,
    /// 1970s vocal rasp & zero-shot Seed-VC tenor timbre intensity (0.0 to 1.0)
    pub vocal_rasp_intensity: f32,
    /// Stereo imaging width (1.0 = normal, 1.25 = wide stadium/analog image)
    pub stereo_width: f32,
    /// Target integrated loudness in LUFS (e.g. -14.0)
    pub target_lufs: f32,
    /// Full DAW channel strips keyed by canonical stem ID (vocals, backing_harmonies, drums, bass, guitar, keys_synths, percussion_fills, ambience_fx, live_recording)
    #[serde(default = "StemChannelStrip::default_studio_channels")]
    pub channels: HashMap<String, StemChannelStrip>,
    /// Dedicated Vocal Sculpting Console parameters (pitch, formant, rasp, de-esser, compression, choir spread, ducking)
    #[serde(default)]
    pub vocal_sculpt: VocalSculptConfig,
    /// Master Bus Mastering Chain, Stereo Phase Hygiene & Multi-Zone Output Routing
    #[serde(default)]
    pub master_bus: MasterBusConfig,
}

impl Default for StemMixConfig {
    fn default() -> Self {
        Self {
            lead_vocal_db: 1.5,
            gospel_choir_db: -1.0,
            drums_db: 0.5,
            dub_bass_db: 1.8,
            guitar_db: 1.2,
            organ_brass_db: -1.5,
            analog_tape_warmth: 0.78,
            tape_echo_wet: 0.34,
            sub_bass_boost_db: 3.2,
            vocal_rasp_intensity: 0.82,
            stereo_width: 1.22,
            target_lufs: -14.0,
            channels: StemChannelStrip::default_studio_channels(),
            vocal_sculpt: VocalSculptConfig::default(),
            master_bus: MasterBusConfig::default(),
        }
    }
}

impl StemMixConfig {
    /// Normalizes legacy or UI stem identifiers to canonical 9-channel mixer IDs.
    pub fn canonical_channel_id(stem_id: &str) -> &'static str {
        match stem_id.to_ascii_lowercase().trim() {
            "vocals" | "vocal" | "lead_vocals" | "raspy_tenor_vocals" | "yue_vocals" => "vocals",
            "backing_harmonies" | "backing_vocals" | "gospel_choir" | "choir" | "harmonies" => "backing_harmonies",
            "drums" | "drum" | "one_drop_drums" => "drums",
            "bass" | "sub_bass" | "dub_bass" => "bass",
            "guitar" | "inpainted_guitar" | "guitar_solo" => "guitar",
            "keys_synths" | "other" | "keys" | "organ" | "synth" | "piano" => "keys_synths",
            "percussion_fills" | "inpainted_drums" | "percussion" | "fills" => "percussion_fills",
            "ambience_fx" | "draft_groove" | "ambience" | "fx" | "strings" => "ambience_fx",
            "live_recording" | "live_mic" | "overdub" | "human_recording" | "mic" => "live_recording",
            _ => "ambience_fx",
        }
    }

    /// Returns true if any channel strip currently has Solo engaged.
    pub fn any_solo(&self) -> bool {
        self.channels.values().any(|ch| ch.solo)
    }

    /// Resolves a sanitized channel strip for any stem ID, bridging legacy dB fields if needed.
    pub fn resolve_channel(&self, stem_id: &str) -> StemChannelStrip {
        let canon = Self::canonical_channel_id(stem_id);
        if let Some(strip) = self.channels.get(canon).or_else(|| self.channels.get(stem_id)) {
            return strip.sanitized();
        }
        if canon == "live_recording" {
            return StemChannelStrip::default_live_recording_channel().sanitized();
        }
        let default_map = StemChannelStrip::default_studio_channels();
        let mut strip = default_map.get(canon).cloned().unwrap_or_default();
        strip.gain_db = match canon {
            "vocals" => self.lead_vocal_db,
            "backing_harmonies" => self.gospel_choir_db,
            "drums" => self.drums_db,
            "bass" => self.dub_bass_db,
            "guitar" => self.guitar_db,
            "keys_synths" => self.organ_brass_db,
            _ => strip.gain_db,
        };
        strip.sanitized()
    }

    /// Updates a channel strip and synchronizes legacy gain dB fields cleanly.
    pub fn set_channel(&mut self, stem_id: &str, strip: StemChannelStrip) {
        let canon = Self::canonical_channel_id(stem_id);
        let clean = strip.sanitized();
        match canon {
            "vocals" => self.lead_vocal_db = clean.gain_db,
            "backing_harmonies" => self.gospel_choir_db = clean.gain_db,
            "drums" => self.drums_db = clean.gain_db,
            "bass" => self.dub_bass_db = clean.gain_db,
            "guitar" => self.guitar_db = clean.gain_db,
            "keys_synths" => self.organ_brass_db = clean.gain_db,
            _ => {}
        }
        self.channels.insert(canon.to_string(), clean);
    }

    /// Synchronizes all legacy scalar dB fields from `channels`.
    pub fn sync_legacy_from_channels(&mut self) {
        self.lead_vocal_db = self.resolve_channel("vocals").gain_db;
        self.gospel_choir_db = self.resolve_channel("backing_harmonies").gain_db;
        self.drums_db = self.resolve_channel("drums").gain_db;
        self.dub_bass_db = self.resolve_channel("bass").gain_db;
        self.guitar_db = self.resolve_channel("guitar").gain_db;
        self.organ_brass_db = self.resolve_channel("keys_synths").gain_db;
    }
}

/// A structural section of a song (e.g., Intro, Verse 1, Chorus, Instrumental Interlude, Guitar Solo, Outro).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SongSection {
    pub section_id: String,
    /// Clean YuE tag without descriptive text inside brackets: "[intro]", "[verse]", "[chorus]", "[instrumental]", "[bridge]", "[guitar solo]", "[outro]"
    pub yue_clean_tag: String,
    /// Human-readable section name: "Intro", "Verse 1", "Chorus", "Instrumental Interlude", etc.
    pub display_label: String,
    /// Production cue moved to genre.txt for YuE, or kept inside brackets for Suno/Udio/ACE-Step
    pub production_cue: String,
    /// Lyric lines sung in this section (empty for purely instrumental sections)
    pub lyrics: Vec<String>,
    /// Number of 4/4 bars in this section
    pub bars: u32,
    /// Chord progression per bar or half-bar (e.g. ["A", "E", "F#m", "D"])
    pub chords: Vec<String>,
    /// Virtuosic lead electric guitar solo intensity (0.0 = offbeat rhythm skank only, 1.0 = stadium blues-rock lead solo)
    pub guitar_solo_intensity: f32,
    /// CryBaby wah-pedal filter envelope depth (0.0 to 1.0)
    pub wah_pedal_depth: f32,
    /// Polyrhythmic snare roll & master drum fill intensity (0.0 to 1.0)
    pub drum_fill_complexity: f32,
    /// Nyabinghi hand-drum polyrhythmic layer intensity (0.0 to 1.0)
    pub nyabinghi_polyrhythm: f32,
    /// Lush female gospel backing choir call-and-response level (0.0 to 1.0)
    pub gospel_choir_level: f32,
    /// Full brass horn section swells level (0.0 to 1.0)
    pub brass_swell_level: f32,
    /// Deep melodic dub sub-bass weight (0.0 to 1.0)
    pub dub_sub_bass_weight: f32,
}

/// Complete, versioned, reusable blueprint for a song in MusicFusion Studio.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SongBlueprint {
    pub song_id: String,
    pub slug: String,
    pub version: u32,
    pub parent_version: Option<u32>,
    pub title: String,
    pub subtitle: String,
    pub style_of_music: String,
    pub bpm: f64,
    pub key_signature: String,
    pub time_signature: String,
    pub sections: Vec<SongSection>,
    pub stem_mix: StemMixConfig,
    pub pipeline_models: PipelineModelStack,
    pub iteration_notes: String,
    pub created_at: String,
}

impl SongBlueprint {
    /// Total number of bars across the entire song.
    pub fn total_bars(&self) -> u32 {
        self.sections.iter().map(|s| s.bars).sum()
    }

    /// Estimated duration of the song in seconds based on BPM and 4/4 bars.
    pub fn estimated_duration_secs(&self) -> f64 {
        let beats = (self.total_bars() * 4) as f64;
        beats * (60.0 / self.bpm.max(40.0))
    }

    /// Generates the clean `genre.txt` expected by `m-a-p/YuE-s1-7B-anneal-en-cot` and `m-a-p/YuE-s1-7B-anneal-en-icl`.
    /// Moves all descriptive instrumental/vocal cues out of the lyric brackets into `genre.txt`.
    pub fn to_yue_genre_txt(&self) -> String {
        let mut cues: Vec<String> = Vec::new();
        cues.push(self.style_of_music.trim().trim_end_matches('.').to_string());
        cues.push(format!("{} BPM", self.bpm.round() as u32));
        cues.push(format!("Key of {}", self.key_signature));

        for sec in &self.sections {
            let cue = sec.production_cue.trim().trim_end_matches('.');
            if !cue.is_empty() && !cues.iter().any(|c| c.eq_ignore_ascii_case(cue)) {
                cues.push(cue.to_string());
            }
        }
        format!("{}.\n", cues.join(", "))
    }

    /// Generates the clean `lyrics.txt` expected by `YuE` (`infer.py`), with strictly clean structural
    /// tags (`[intro]`, `[verse]`, `[chorus]`, `[instrumental]`, `[bridge]`, `[guitar solo]`, `[outro]`)
    /// separated by double line breaks (`\n\n`) and no descriptive clutter inside the brackets.
    pub fn to_yue_lyrics_txt(&self) -> String {
        let mut blocks: Vec<String> = Vec::new();
        for sec in &self.sections {
            let clean_tag = if sec.yue_clean_tag.starts_with('[') && sec.yue_clean_tag.ends_with(']') {
                sec.yue_clean_tag.to_lowercase()
            } else {
                format!("[{}]", sec.yue_clean_tag.to_lowercase())
            };
            if sec.lyrics.is_empty() {
                blocks.push(clean_tag);
            } else {
                let lines = sec.lyrics.join("\n");
                blocks.push(format!("{}\n{}", clean_tag, lines));
            }
        }
        format!("{}\n", blocks.join("\n\n"))
    }

    /// Generates the full custom-mode prompt for Suno v6, Udio, and ACE-Step 1.5 with rich bracketed
    /// production directions (`[Intro: Warm analog tape hiss...]`, `[Verse 1: Soulful raspy...]`, etc.).
    pub fn to_suno_udio_custom_txt(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("Style of Music: {}\n\n", self.style_of_music));
        let mut blocks: Vec<String> = Vec::new();
        for sec in &self.sections {
            let header = if sec.production_cue.trim().is_empty() {
                format!("[{}]", sec.display_label)
            } else {
                format!("[{}: {}]", sec.display_label, sec.production_cue.trim())
            };
            if sec.lyrics.is_empty() {
                blocks.push(header);
            } else {
                blocks.push(format!("{}\n{}", header, sec.lyrics.join("\n")));
            }
        }
        out.push_str(&blocks.join("\n\n"));
        out.push('\n');
        out
    }

    /// Flagship Preset 1: "One Love Shining (One Heart, One Destiny)" — Glorifying Human Love & Compassion
    /// 1977 Roots Reggae Anthem at 76 BPM in A Major, with soulful raspy Jamaican male tenor vocals,
    /// lush call-and-response female gospel choir, virtuosic psychedelic blues-rock guitar solos,
    /// and master polyrhythmic one-drop & nyabinghi drumming.
    pub fn default_one_love_shining_anthem() -> Self {
        Self {
            song_id: "song-one-love-shining-1977".to_string(),
            slug: "one_love_shining_1977".to_string(),
            version: 1,
            parent_version: None,
            title: "One Love Shining (One Heart, One Destiny)".to_string(),
            subtitle: "1977 Roots Reggae & Psychedelic Blues-Rock Fusion Anthem".to_string(),
            style_of_music: "1977 roots reggae anthem, soulful raspy Jamaican male tenor vocals, spiritual and uplifting, 76 BPM, hypnotic one drop master drumming with complex polyrhythmic snare rolls and deep sub bass, virtuosic soaring psychedelic blues rock electric guitar solos, warm analog tape production, lush gospel backing choir.".to_string(),
            bpm: 76.0,
            key_signature: "A Major".to_string(),
            time_signature: "4/4".to_string(),
            sections: vec![
                SongSection {
                    section_id: "intro".to_string(),
                    yue_clean_tag: "[intro]".to_string(),
                    display_label: "Intro".to_string(),
                    production_cue: "Warm analog tape hiss, intricate syncopated rimshot drum groove, deep melodic dub bassline, crying blues-rock electric guitar lead".to_string(),
                    lyrics: vec![],
                    bars: 4,
                    chords: vec!["A".to_string(), "E".to_string(), "F#m".to_string(), "D".to_string()],
                    guitar_solo_intensity: 0.78,
                    wah_pedal_depth: 0.65,
                    drum_fill_complexity: 0.75,
                    nyabinghi_polyrhythm: 0.55,
                    gospel_choir_level: 0.20,
                    brass_swell_level: 0.25,
                    dub_sub_bass_weight: 0.90,
                },
                SongSection {
                    section_id: "verse_1".to_string(),
                    yue_clean_tag: "[verse]".to_string(),
                    display_label: "Verse 1".to_string(),
                    production_cue: "Soulful raspy Jamaican tenor vocal, intimate and rhythmic, steady offbeat skank guitar and bubbling Hammond organ".to_string(),
                    lyrics: vec![
                        "We walk this earth under the same bright sun,".to_string(),
                        "Bound by a heart where every pulse is one,".to_string(),
                        "No matter where you roam or where you fall,".to_string(),
                        "The gentle touch of mercy heals us all,".to_string(),
                        "A simple smile can chase the dark away,".to_string(),
                        "And turn the coldest night into the day.".to_string(),
                    ],
                    bars: 8,
                    chords: vec![
                        "A".to_string(), "E".to_string(), "F#m".to_string(), "D".to_string(),
                        "A".to_string(), "D".to_string(), "E".to_string(), "A".to_string(),
                    ],
                    guitar_solo_intensity: 0.15,
                    wah_pedal_depth: 0.20,
                    drum_fill_complexity: 0.45,
                    nyabinghi_polyrhythm: 0.40,
                    gospel_choir_level: 0.25,
                    brass_swell_level: 0.10,
                    dub_sub_bass_weight: 0.88,
                },
                SongSection {
                    section_id: "chorus_1".to_string(),
                    yue_clean_tag: "[chorus]".to_string(),
                    display_label: "Chorus".to_string(),
                    production_cue: "Anthemic, powerful, lush call-and-response female gospel backing choir, full brass horn section swells".to_string(),
                    lyrics: vec![
                        "One love shining through the pouring rain,".to_string(),
                        "Soft compassion washing out the pain,".to_string(),
                        "Holding every brother by the hand,".to_string(),
                        "Spreading grace across the weary land,".to_string(),
                        "With every open heart we find our way,".to_string(),
                        "Love is the only light that stays.".to_string(),
                    ],
                    bars: 8,
                    chords: vec![
                        "A".to_string(), "D".to_string(), "A".to_string(), "E".to_string(),
                        "F#m".to_string(), "D".to_string(), "E".to_string(), "A".to_string(),
                    ],
                    guitar_solo_intensity: 0.30,
                    wah_pedal_depth: 0.35,
                    drum_fill_complexity: 0.68,
                    nyabinghi_polyrhythm: 0.60,
                    gospel_choir_level: 0.95,
                    brass_swell_level: 0.90,
                    dub_sub_bass_weight: 0.95,
                },
                SongSection {
                    section_id: "interlude_solo".to_string(),
                    yue_clean_tag: "[instrumental]".to_string(),
                    display_label: "Instrumental Interlude".to_string(),
                    production_cue: "Virtuosic, soaring electric guitar solo with heavy sustain, soulful string bends, and wah pedal phrasing".to_string(),
                    lyrics: vec![],
                    bars: 6,
                    chords: vec![
                        "F#m".to_string(), "D".to_string(), "A".to_string(), "E".to_string(),
                        "F#m".to_string(), "E".to_string(),
                    ],
                    guitar_solo_intensity: 0.94,
                    wah_pedal_depth: 0.90,
                    drum_fill_complexity: 0.82,
                    nyabinghi_polyrhythm: 0.70,
                    gospel_choir_level: 0.30,
                    brass_swell_level: 0.40,
                    dub_sub_bass_weight: 0.92,
                },
                SongSection {
                    section_id: "verse_2".to_string(),
                    yue_clean_tag: "[verse]".to_string(),
                    display_label: "Verse 2".to_string(),
                    production_cue: "Dynamic drum fills, polyrhythmic percussion breakdown with nyabinghi hand drums, passionate vocal delivery".to_string(),
                    lyrics: vec![
                        "To look into the eyes of someone near,".to_string(),
                        "And wipe away the bitter trace of fear,".to_string(),
                        "To share the heavy load and ease the strain,".to_string(),
                        "And walk beside them through the wind and rain,".to_string(),
                        "For human kindness is a sacred spark,".to_string(),
                        "That guides the wandering spirit through the dark.".to_string(),
                    ],
                    bars: 8,
                    chords: vec![
                        "A".to_string(), "E".to_string(), "F#m".to_string(), "D".to_string(),
                        "A".to_string(), "D".to_string(), "E".to_string(), "A".to_string(),
                    ],
                    guitar_solo_intensity: 0.22,
                    wah_pedal_depth: 0.30,
                    drum_fill_complexity: 0.85,
                    nyabinghi_polyrhythm: 0.92,
                    gospel_choir_level: 0.40,
                    brass_swell_level: 0.25,
                    dub_sub_bass_weight: 0.90,
                },
                SongSection {
                    section_id: "bridge".to_string(),
                    yue_clean_tag: "[bridge]".to_string(),
                    display_label: "Bridge".to_string(),
                    production_cue: "Stripped back to just deep bass, complex master snare rolls, and raw, emotional acapella-style lead vocals".to_string(),
                    lyrics: vec![
                        "Love is the breath we share,".to_string(),
                        "The quiet comfort there,".to_string(),
                        "No wall can keep it out,".to_string(),
                        "It conquers every doubt.".to_string(),
                    ],
                    bars: 4,
                    chords: vec!["F#m".to_string(), "D".to_string(), "Bm".to_string(), "E".to_string()],
                    guitar_solo_intensity: 0.10,
                    wah_pedal_depth: 0.15,
                    drum_fill_complexity: 0.96,
                    nyabinghi_polyrhythm: 0.88,
                    gospel_choir_level: 0.65,
                    brass_swell_level: 0.15,
                    dub_sub_bass_weight: 1.0,
                },
                SongSection {
                    section_id: "guitar_solo".to_string(),
                    yue_clean_tag: "[guitar solo]".to_string(),
                    display_label: "Guitar Solo".to_string(),
                    production_cue: "Extended, mind blowing stadium rock guitar solo weaving through the heavy roots reggae rhythm".to_string(),
                    lyrics: vec![],
                    bars: 8,
                    chords: vec![
                        "A".to_string(), "E".to_string(), "F#m".to_string(), "D".to_string(),
                        "A".to_string(), "D".to_string(), "E".to_string(), "A".to_string(),
                    ],
                    guitar_solo_intensity: 1.0,
                    wah_pedal_depth: 0.95,
                    drum_fill_complexity: 0.92,
                    nyabinghi_polyrhythm: 0.85,
                    gospel_choir_level: 0.50,
                    brass_swell_level: 0.60,
                    dub_sub_bass_weight: 0.96,
                },
                SongSection {
                    section_id: "outro".to_string(),
                    yue_clean_tag: "[outro]".to_string(),
                    display_label: "Outro".to_string(),
                    production_cue: "Full band crescendo, uplifting choir harmonies, intricate drum solo flourishes fading out into warm analog tape echo".to_string(),
                    lyrics: vec![
                        "Feel the love surrounding,".to_string(),
                        "Every heart abounding,".to_string(),
                        "One heart, one destiny,".to_string(),
                        "Walking in the light, Free.".to_string(),
                    ],
                    bars: 6,
                    chords: vec![
                        "A".to_string(), "D".to_string(), "A".to_string(), "E".to_string(),
                        "D".to_string(), "A".to_string(),
                    ],
                    guitar_solo_intensity: 0.82,
                    wah_pedal_depth: 0.75,
                    drum_fill_complexity: 0.95,
                    nyabinghi_polyrhythm: 0.90,
                    gospel_choir_level: 1.0,
                    brass_swell_level: 0.95,
                    dub_sub_bass_weight: 0.95,
                },
            ],
            stem_mix: StemMixConfig::default(),
            pipeline_models: PipelineModelStack::default(),
            iteration_notes: "Initial v1 flagship production: One Love Shining (1977 Roots Reggae & Virtuosic Blues-Rock Guitar/Drum Fusion)".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    /// Flagship Preset 2: "Rise Up Together (Break Every Chain)" — Freedom & Unity Anthem
    /// Contains the first set of lyrics from the user's specification.
    pub fn default_rise_up_together_anthem() -> Self {
        let mut bp = Self::default_one_love_shining_anthem();
        bp.song_id = "song-rise-up-together-1977".to_string();
        bp.slug = "rise_up_together_1977".to_string();
        bp.title = "Rise Up Together (Break Every Chain)".to_string();
        bp.subtitle = "1977 Roots Reggae Freedom & Unity Anthem".to_string();
        bp.sections[1].lyrics = vec![
            "They try to build walls across the fertile land,".to_string(),
            "To divide the brother from the sister and the man,".to_string(),
            "They count up the silver and they hoard up the gold,".to_string(),
            "While the fire of the spirit is left out in the cold,".to_string(),
            "But the roots run deep beneath the concrete stone,".to_string(),
            "And the seed of freedom is a truth well known.".to_string(),
        ];
        bp.sections[2].lyrics = vec![
            "Rise up together let the trumpet sound,".to_string(),
            "Break every chain that is holding us down,".to_string(),
            "More than a river when the rains descend,".to_string(),
            "A love like a mountain that will never end,".to_string(),
            "Hear the drumbeat echo through the open sky,".to_string(),
            "We were born to conquer and we will not die.".to_string(),
        ];
        bp.sections[4].lyrics = vec![
            "They sell you the poison and they wrap it in a smile,".to_string(),
            "Keeping the people on the treadmill for a mile,".to_string(),
            "They want us to whisper when we ought to shout,".to_string(),
            "To live in the darkness and to feed on doubt,".to_string(),
            "But the dawn is breaking and the shadows retreat,".to_string(),
            "As the marching millions bring the healing beat.".to_string(),
        ];
        bp.sections[5].lyrics = vec![
            "Hold the line when the pressure is high,".to_string(),
            "Look to the stars in the midnight sky,".to_string(),
            "No weapon formed against the soul can stand,".to_string(),
            "When freedom walks across the ancient land.".to_string(),
        ];
        bp.sections[7].lyrics = vec![
            "Hear the drum beat calling,".to_string(),
            "Hear the walls come falling,".to_string(),
            "One heart, one destiny,".to_string(),
            "Walking in the light, Free.".to_string(),
        ];
        bp.iteration_notes = "Initial v1 preset: Rise Up Together (Freedom & Unity Roots Reggae Anthem)".to_string();
        bp
    }
}
