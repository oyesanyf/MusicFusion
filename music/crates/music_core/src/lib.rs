//! `music_core`: Core domain data structures, universal genre taxonomy, state management,
//! audio telemetry inspection, and song blueprints for the AI Music Producer Agent.

pub mod blueprint;
pub mod error;
pub mod genre;
pub mod prompt_parser;
pub mod rl_contracts;
pub mod schema;
pub mod state;
pub mod telemetry;

pub use error::{MusicCoreError, Result};
pub use genre::{GenreCategory, GenrePreset, GenreRegistry, GenreTaxonomy, ModalScale, RhythmGroove};
pub use prompt_parser::PromptMusicIntent;
pub use rl_contracts::{
    AcousticFeatureVector, BaselineBenchmarkSummary, BlendedStyleProfile, ComplianceStatus,
    CompositeRewardBreakdown, ConfidenceInterval95, DpoPreferencePair, LegalComplianceInfo,
    LegalOriginalityReport, ReferenceWavMeta, SingleFileOriginalityAudit,
};
pub use schema::{
    MasterBusConfig, PipelineModelStack, SongBlueprint, SongSection, StemChannelStrip,
    StemMixConfig, TypedDecisionTrace, VocalSculptConfig, ALL_MIXER_STEMS, CANONICAL_MIXER_STEMS,
};
pub use state::{
    DecisionMode, EngineMode, LyricsMode, MusicProductionState, STEM_AMBIENCE_FX,
    STEM_BACKING_HARMONIES, STEM_BASS, STEM_DRAFT_GROOVE, STEM_DRUMS, STEM_FINAL_MASTER,
    STEM_GUITAR, STEM_INPAINTED_DRUMS, STEM_INPAINTED_GUITAR, STEM_KEYS_SYNTHS,
    STEM_LIVE_RECORDING, STEM_OTHER, STEM_PERCUSSION_FILLS, STEM_RASPY_TENOR_VOCALS,
    STEM_YUE_INSTRUMENTALS, STEM_YUE_VOCALS,
};
pub use telemetry::StemTelemetry;
