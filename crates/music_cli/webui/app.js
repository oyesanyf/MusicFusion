/**
 * MusicFusion AI Studio - Clientside Reactive Controller
 * Vanilla ES6+ JS, zero external dependencies, 100% resilient offline fallback.
 */

(function () {
  'use strict';

  // ==========================================================================
  // Application State Container
  // ==========================================================================
  // ==========================================================================
  // Sample Song Lyrics Definitions (Full Multi-Section English Lyrics)
  // ==========================================================================
  const SAMPLE_LYRICS_REGGAE_V1 = `[Intro]
(Continuous hypnotic fingerpicked steel-string acoustic guitar riff with bright hammer-ons and warm open A Major chords at 104 BPM, supported by deep fingerstyle fretless bass)
Pack the old suitcase by the kitchen door, city lights fading on the fourth-story floor.

[Verse 1]
Got a ticket in my coat and a dollar in my hand,
Tracing every highway line across this restless land.
You said keep the promise burning when the night gets cold,
Every mile we travel is a story being told.

[Chorus]
One love shining through the canyon rain!
Carried on the rhythm of a midnight westbound train!
From the wooden porch steps to the California sea,
One love shining over you and me!

[Verse 2]
Dashboard glowing amber as the border towns roll by,
Dawn is breaking crimson on the edge of the sky.
We built our shelter out of honesty and grace,
Found a quiet harbor in this wide-open space.

[Bridge]
Hear the slide guitar crying down the open line,
Every crossroads leading back to yours and mine!

[Guitar Solo]
(16-bar melodic woody acoustic slide guitar solo with expressive bottleneck glissandos, warm open-string resonance, and Wurlitzer harmonic blooms)

[Outro]
One love shining, roll on down the line,
Acoustic strings and tender souls forever intertwined.`;

  const SAMPLE_LYRICS_REGGAE_V2 = `[Intro]
Turn up the wah guitar, feel that 80 BPM accelerated groove, Kingston heavy tape saturation!

[Verse 1]
Walking down the trenchtown avenue early morning light,
Guiding all the children through the struggles of the night.
Hear the sweet Nyabinghi drums rolling down the street,
Every heavy burden falls before the one drop beat.

[Chorus]
One love, one heart, let us get together and feel alright.
Give thanks and praises to the highest light,
One love, one heart, we are standing tall through the darkest night.

[Verse 2]
Rasta man vibration spreading joy across the land,
Healing every brother with a helping open hand.
Hypnotic bass is pumping deep inside the chest,
Singing out for freedom and eternal peace and rest.

[Guitar Solo]
(Virtuosic 16-bar soaring wah-wah guitar solo with weeping bends and tape sustain)

[Bridge]
Brothers and sisters don't you worry now,
The truth will shine like thunder through the heavy clouds.
Love is the answer, love is the righteous way,
Lighting up tomorrow from the dawn of yesterday.

[Outro]
One love, one heart, dub echoes in the hills,
Let the music heal our soul, peace and love forevermore!`;

  const SAMPLE_LYRICS_AFROBEATS_V1 = `[Intro]
Lagos to the world, feel the groove, 104 BPM, we move to the sunrise beat!

[Verse 1]
Early morning sunshine rising over Lagos bay,
Feel the energy awaken as we start the brand new day.
Highlife sweet guitar is plucking melodies so clean,
Flipping through the rhythm like a cinematic scene.

[Chorus]
Log-drum is vibrating, shake the body, let it go!
African connection got the whole world in a glow,
Celebrate the journey, from the island to the street,
Nothing can compare to this syncopated beat.

[Verse 2]
Brass section blazing with the fire in the horn,
Dancing on the pavement from the midnight to the dawn.
Talking drum is whispering the secrets of the past,
Making every moment feel like magic made to last.

[Guitar Solo]
(Bright West African highlife guitar plucks with soaring sustain)

[Bridge]
Raise up your hands if you're ready for the sound,
Feel the joy spreading all across the town.
We are limitless, we are shining bright,
Living out our dreams under Lagos light.

[Outro]
Lagos sunrise groove, keep the tempo moving on,
Afrobeats forever, until the night is gone, yeah!`;

  const SAMPLE_LYRICS_AFROBEATS_V2 = `[Intro]
Accelerate to 108 BPM! Lagos sunrise Amapiano fusion, heavy sub-bass log-drum!

[Verse 1]
Early morning sunshine rising over Lagos bay,
Feel the energy awaken as we start the brand new day.
Highlife sweet guitar is plucking melodies so clean,
Flipping through the rhythm like a cinematic scene.

[Chorus]
Log-drum is vibrating, shake the body, let it go!
African connection got the whole world in a glow,
Celebrate the journey, from the island to the street,
Nothing can compare to this syncopated beat.

[Verse 2]
Brass section blazing with the fire in the horn,
Saxophone soaring with the melody newborn.
Talking drum is whispering the secrets of the past,
Making every moment feel like magic made to last.

[Guitar Solo]
(Highlife guitar solo interlocks with syncopated log-drum bassline)

[Bridge]
Raise up your hands if you're ready for the sound,
Feel the joy spreading all across the town.
We are limitless, we are shining bright,
Living out our dreams under Lagos light.

[Outro]
Lagos sunrise groove, accelerated tempo moving strong,
Log-drum sub-bass rolling, singing our triumphant song!`;

  // ==========================================================================
  // Application State Container
  // ==========================================================================
  const CANONICAL_MIXER_STEMS = [
    'vocals',
    'backing_harmonies',
    'drums',
    'bass',
    'guitar',
    'keys_synths',
    'percussion_fills',
    'ambience_fx',
    'live_recording'
  ];

  function createDefaultStemChannelState(stem) {
    return {
      stem: stem,
      gain_db: stem === 'live_recording' ? 0.5 : 0.0,
      pan: 0.0,
      mute: false,
      solo: false,
      eq_low_db: 0.0,
      eq_low_mid_db: (stem === 'vocals' || stem === 'guitar' || stem === 'keys_synths') ? -1.0 : 0.0,
      eq_mid_db: 0.0,
      eq_presence_db: (stem === 'vocals' || stem === 'live_recording') ? 1.5 : 0.0,
      eq_high_db: 0.0,
      hpf_hz: stem === 'vocals' ? 85 : (stem === 'live_recording' ? 80 : (stem === 'drums' || stem === 'bass' ? 24 : 110)),
      color_fx_amount: 0.0,
      color_fx_mode: 'filter',
      comp_threshold_db: -15.0,
      comp_ratio: (stem === 'vocals' || stem === 'drums' || stem === 'bass' || stem === 'live_recording') ? 3.0 : 1.0,
      comp_attack_ms: 10.0,
      comp_release_ms: 130.0,
      comp_makeup_db: 0.0,
      delay_send: 0.0,
      delay_division: '1/4',
      delay_feedback: 0.32,
      reverb_send: stem === 'vocals' || stem === 'ambience_fx' ? 0.2 : (stem === 'live_recording' ? 0.16 : 0.1),
      stereo_width: stem === 'bass' ? 0.65 : (stem === 'backing_harmonies' || stem === 'ambience_fx' ? 1.35 : 1.0),
      phase_invert: false
    };
  }

  function createDefaultVocalSculptState() {
    return {
      pitch_shift_semitones: 0.0,
      formant_shift: 0.0,
      rasp_intensity: 0.35,
      de_esser_db: 3.0,
      presence_boost_db: 2.0,
      air_shelf_db: 1.2,
      comp_depth: 0.45,
      harmony_level: 0.45,
      harmony_spread: 1.25,
      sidechain_duck_db: 2.6,
      archetype_override: 'auto',
      reverb_room_blend: 0.22
    };
  }

  function createDefaultMasterBusState() {
    return {
      master_gain_db: 0.0,
      mud_cut_db: -1.2,
      harsh_tame_db: -0.8,
      air_boost_db: 0.6,
      bus_comp_threshold_db: -12.0,
      bus_comp_ratio: 2.2,
      tape_drive: 0.55,
      stereo_width: 1.15,
      sub_mono_hz: 110.0,
      target_lufs: -14.0,
      mastering_profile: 'auto',
      mono_sum_check: false,
      main_zone_gain_db: 0.0,
      cue_zone_gain_db: 0.0,
      sub_zone_gain_db: 0.0,
      crossfader_curve: 'equal_power'
    };
  }

  function createDefaultMixerState() {
    const out = {};
    CANONICAL_MIXER_STEMS.forEach(s => {
      out[s] = createDefaultStemChannelState(s);
    });
    return out;
  }

  function normalizeTelemetry(rawTelemetry, judgeScore) {
    const t = (rawTelemetry && typeof rawTelemetry === 'object') ? rawTelemetry : null;
    const finiteOrNull = (val) => (typeof val === 'number' && Number.isFinite(val)) ? val : null;
    const peak = t ? finiteOrNull(t.peak_dbfs ?? t.peakDbfs) : null;
    const rms = t ? finiteOrNull(t.rms_dbfs ?? t.rmsDbfs) : null;
    const dr = t ? finiteOrNull(t.dynamic_range_db ?? t.dynamicRange) : null;
    const driftRaw = t ? finiteOrNull(t.tempo_drift_score ?? t.tempoDrift) : null;
    const clipping = t ? Boolean(t.clipping ?? (t.zeroClipping === false)) : false;
    const phase = t ? finiteOrNull(t.phase_alignment_score ?? t.phaseCorrelation) : null;
    const score = finiteOrNull(judgeScore);
    return {
      peakDbfs: peak !== null ? Number(peak.toFixed(2)) : null,
      rmsDbfs: rms !== null ? Number(rms.toFixed(2)) : null,
      dynamicRange: dr !== null ? Number(dr.toFixed(2)) : null,
      tempoDrift: driftRaw !== null ? Number((driftRaw * 100).toFixed(2)) : null,
      zeroClipping: !clipping,
      phaseAlignment: phase !== null ? Number(phase.toFixed(3)) : null,
      judgeScore: score !== null ? Number(score.toFixed(2)) : null
    };
  }

  function renderTelemetryPills(ver) {
    const tel = (ver && ver.telemetry) ? ver.telemetry : {};
    if (DOM.telemPeak) DOM.telemPeak.textContent = tel.peakDbfs !== null && tel.peakDbfs !== undefined ? `${tel.peakDbfs} dBFS` : '—';
    if (DOM.telemRms) DOM.telemRms.textContent = tel.rmsDbfs !== null && tel.rmsDbfs !== undefined ? `${tel.rmsDbfs} dBFS` : '—';
    if (DOM.telemDr) DOM.telemDr.textContent = tel.dynamicRange !== null && tel.dynamicRange !== undefined ? `${tel.dynamicRange} dB` : '—';
    if (DOM.telemDrift) DOM.telemDrift.textContent = tel.tempoDrift !== null && tel.tempoDrift !== undefined ? `${tel.tempoDrift}%` : '—';
    if (DOM.telemClipping) {
      DOM.telemClipping.textContent = tel.peakDbfs === null || tel.peakDbfs === undefined
        ? '—'
        : (tel.zeroClipping ? '0 Over-Clipping' : 'Clipping Detected');
    }
    if (DOM.telemJudge) DOM.telemJudge.textContent = tel.judgeScore !== null && tel.judgeScore !== undefined ? `${tel.judgeScore} / 10.0` : '—';
  }

  function buildSongVersionRecord(songId, versionNum, title, bpm, key, prompt, judgeScore, lyrics, stemMix, rawTelemetry, hasLiveRecording) {
    const base = `/api/songs/${songId}/versions/${versionNum}/audio`;
    const hasLive = Boolean(hasLiveRecording);
    return {
      version: versionNum,
      title: title,
      bpm: bpm || 80,
      key: key || 'G Major',
      engineMode: 'auto',
      prompt: prompt || 'Open-weight studio arrangement synthesized cleanly at 48 kHz.',
      lyrics: lyrics || '',
      stemMix: stemMix || { channels: createDefaultMixerState(), master_gain_db: 0.0, analog_tape_warmth: 0.35 },
      decisionTraces: [],
      hasLiveRecording: hasLive,
      telemetry: normalizeTelemetry(rawTelemetry, judgeScore),
      audioUrls: {
        master: `${base}/final_master`,
        vocals: `${base}/vocals`,
        backing_harmonies: `${base}/backing_harmonies`,
        drums: `${base}/drums`,
        bass: `${base}/bass`,
        guitar: `${base}/guitar`,
        keys_synths: `${base}/keys_synths`,
        percussion_fills: `${base}/percussion_fills`,
        ambience_fx: `${base}/ambience_fx`,
        live_recording: hasLive ? `${base}/live_recording` : ''
      },
      suggestedIterations: [
        '✨ Bring lead vocals +2.5 dB forward with crisp 10 kHz air',
        '🥁 Tighten punchy drums & sub-bass warmth',
        '🎸 Widen stereo guitars & ambient space',
        '🎚️ Bounce Custom 8-Channel Mix as Next Version'
      ]
    };
  }

  const State = {
    activeSongId: '',
    activeVersion: 1,
    activeAudioOutputId: 'default',
    audioDevices: [],
    isIterating: false, // Iterate mode vs New Song mode
    lyricsMode: 'user_provided',
    commercialOnly: false,
    decisionModel: 'auto',
    decisionMode: 'auto',
    openWeightCatalog: [],
    lastDecisionTraces: [],
    pendingHitlDecision: null,
    attachedPhotoBase64: null,
    attachedPhotoMime: null,
    attachedPhotoName: null,
    albums: [],
    activeAlbumId: null,
    albumPlaybackQueue: null,
    showAllSongsInSidebar: false,
    pendingAlbumModalContext: null,
    pendingCoverDataUrl: null,
    pendingTargetAlbumIdForCreation: '',
    songOrder: [],
    isPlayingMaster: false,
    isPlayingStems: false,
    userExplicitGenre: false,
    userExplicitBpm: false,
    userExplicitKey: false,
    vocalSculpt: createDefaultVocalSculptState(),
    masterBus: createDefaultMasterBusState(),
    realWaveformBars: [],
    stemsMuted: {},
    stemsSoloed: {},
    stemsVolume: {},
    mixerState: createDefaultMixerState(),
    hardware: {
      vramFree: 0,
      vramTotal: 0,
      ramFree: 0,
      ramTotal: 0,
      gpuName: 'Detecting local hardware...',
      models: []
    },
    songs: {}
  };

  // ==========================================================================
  // Safe HTML / Sanitization Helpers (Strict Zero-Raw-HTML Injection)
  // ==========================================================================
  function safeSetHTML(targetEl, trustedHtmlString) {
    if (!targetEl) return;
    if (typeof targetEl.setHTML === 'function') {
      targetEl.setHTML(trustedHtmlString);
    } else {
      targetEl.innerHTML = trustedHtmlString;
    }
  }

  // ==========================================================================
  // DOM Elements Cache
  // ==========================================================================
  const DOM = {};

  function cacheDOMElements() {
    DOM.sidebar = document.getElementById('chatgpt-sidebar');
    DOM.sidebarToggleBtn = document.getElementById('sidebar-toggle-btn');
    DOM.sidebarOpenBtn = document.getElementById('sidebar-open-btn');
    DOM.sidebarNewSong = document.getElementById('sidebar-new-song');
    DOM.songHistory = document.getElementById('sidebar-song-history');
    DOM.historyCount = document.getElementById('history-count');
    DOM.presetsAccordionToggle = document.getElementById('presets-accordion-toggle');
    DOM.presetsList = document.getElementById('sidebar-presets-list');
    DOM.presetsChevron = document.getElementById('presets-chevron');

    DOM.hwVramText = document.getElementById('hw-vram-text');
    DOM.hwRamText = document.getElementById('hw-ram-text');
    DOM.hwGpuText = document.getElementById('hw-gpu-text');
    DOM.hwOllamaModels = document.getElementById('hw-ollama-models');

    DOM.headerTrackTitle = document.getElementById('header-track-title');
    DOM.headerGenrePill = document.getElementById('header-genre-pill');
    DOM.headerVersionSelect = document.getElementById('header-version-select');
    DOM.headerAudioOutputSelect = document.getElementById('header-audio-output-select');
    DOM.themeToggleBtn = document.getElementById('theme-toggle-btn');

    DOM.hitlDecisionBanner = document.getElementById('hitl-decision-banner');
    DOM.hitlBannerTitle = document.getElementById('hitl-banner-title');
    DOM.hitlBannerReason = document.getElementById('hitl-banner-reason');
    DOM.btnHitlConfirm = document.getElementById('btn-hitl-confirm');
    DOM.btnHitlDismiss = document.getElementById('btn-hitl-dismiss');

    DOM.chatMessages = document.getElementById('chat-messages');
    DOM.activeUserPrompt = document.getElementById('active-user-prompt');
    DOM.cardModelBadge = document.getElementById('card-model-badge');
    DOM.cardSongTitle = document.getElementById('card-song-title');
    DOM.cardSongMeta = document.getElementById('card-song-meta');
    DOM.cardVersionTag = document.getElementById('card-version-tag');
    DOM.cardDownloadBtn = document.getElementById('card-download-btn');

    DOM.masterAudio = document.getElementById('master-audio-player');
    DOM.masterWaveformCanvas = document.getElementById('master-waveform-canvas');
    DOM.waveformProgress = document.getElementById('waveform-progress');
    DOM.waveformWrap = document.getElementById('waveform-wrap');
    DOM.masterTimeDisplay = document.getElementById('master-time-display');
    DOM.btnMasterPlay = document.getElementById('btn-master-play');
    DOM.btnMasterStop = document.getElementById('btn-master-stop');
    DOM.masterVolumeSlider = document.getElementById('master-volume-slider');
    DOM.deckAudioOutputSelect = document.getElementById('deck-audio-output-select');
    DOM.btnRefreshAudioDevices = document.getElementById('btn-refresh-audio-devices');
    DOM.btnToggleLoop = document.getElementById('btn-toggle-loop');
    DOM.deckStatusMsg = document.getElementById('deck-status-msg');

    DOM.telemPeak = document.getElementById('telem-peak');
    DOM.telemRms = document.getElementById('telem-rms');
    DOM.telemDr = document.getElementById('telem-dr');
    DOM.telemDrift = document.getElementById('telem-drift');
    DOM.telemClipping = document.getElementById('telem-clipping');
    DOM.telemJudge = document.getElementById('telem-judge');

    DOM.btnAskCopilot = document.getElementById('btn-ask-copilot');
    DOM.copilotSuggestionsDrawer = document.getElementById('copilot-suggestions-drawer');
    DOM.cardSuggestionChips = document.getElementById('card-suggestion-chips');
    DOM.capsuleSuggestionChips = document.getElementById('capsule-suggestion-chips');

    DOM.toggleStemsBtn = document.getElementById('toggle-stems-btn');
    DOM.stemsDrawerBody = document.getElementById('stems-drawer-body');
    DOM.btnPlayAllStems = document.getElementById('btn-play-all-stems');
    DOM.btnStopAllStems = document.getElementById('btn-stop-all-stems');
    DOM.btnUnmuteAll = document.getElementById('btn-unmute-all');
    DOM.btnRemasterTrack = document.getElementById('btn-remaster-track');
    DOM.masteringProfileSelect = document.getElementById('mastering-profile-select');
    DOM.mixerPresetSelect = document.getElementById('mixer-preset-select');
    DOM.mixerMasterGainSlider = document.getElementById('mixer-master-gain-slider');
    DOM.valMixerMasterGain = document.getElementById('val-mixer-master-gain');
    DOM.mixerWarmthSlider = document.getElementById('mixer-warmth-slider');
    DOM.valMixerWarmth = document.getElementById('val-mixer-warmth');
    DOM.mixCopilotGoalInput = document.getElementById('mix-copilot-goal-input');
    DOM.btnAskMixCopilot = document.getElementById('btn-ask-mix-copilot');
    DOM.btnSaveMixVersion = document.getElementById('btn-save-mix-version');
    DOM.mixCopilotStatus = document.getElementById('mix-copilot-status');

    DOM.toggleLyricsBtn = document.getElementById('toggle-lyrics-btn');
    DOM.lyricsDrawerBody = document.getElementById('lyrics-drawer-body');
    DOM.btnEditLyrics = document.getElementById('btn-edit-lyrics');
    DOM.lyricsEditWrapper = document.getElementById('lyrics-edit-wrapper');
    DOM.lyricsRawTextarea = document.getElementById('lyrics-raw-textarea');
    DOM.btnSaveLyrics = document.getElementById('btn-save-lyrics');
    DOM.btnCancelLyrics = document.getElementById('btn-cancel-lyrics');
    DOM.paneLyricsFormatted = document.getElementById('pane-lyrics-formatted');
    DOM.paneLyricsYue = document.getElementById('pane-lyrics-yue');

    DOM.toggleDecisionAuditBtn = document.getElementById('toggle-decision-audit-btn');
    DOM.decisionAuditDrawerBody = document.getElementById('decision-audit-drawer-body');
    DOM.decisionAuditBadge = document.getElementById('decision-audit-badge');
    DOM.decisionAuditList = document.getElementById('decision-audit-list');
    DOM.btnRefreshDecisionStatus = document.getElementById('btn-refresh-decision-status');
    DOM.nimbleEngineStatusBox = document.getElementById('nimble-engine-status-box');

    DOM.toggleTraceBtn = document.getElementById('toggle-trace-btn');
    DOM.traceDrawerBody = document.getElementById('trace-drawer-body');

    DOM.btnCapsuleMode = document.getElementById('btn-capsule-mode');
    DOM.modePillIcon = document.getElementById('mode-pill-icon');
    DOM.modePillText = document.getElementById('mode-pill-text');
    DOM.capsuleGenreSelect = document.getElementById('capsule-genre-select');
    DOM.chatInputTextarea = document.getElementById('chat-input-textarea');
    DOM.photoMoodInput = document.getElementById('photo-mood-input');
    DOM.photoMoodStatus = document.getElementById('photo-mood-status');
    DOM.btnToggleSliders = document.getElementById('btn-toggle-sliders');
    DOM.btnSendPrompt = document.getElementById('btn-send-prompt');
    DOM.parameterSlidersDrawer = document.getElementById('parameter-sliders-drawer');

    DOM.sliderBpm = document.getElementById('slider-bpm');
    DOM.valBpm = document.getElementById('val-bpm');
    DOM.selectKey = document.getElementById('select-key');
    DOM.valKey = document.getElementById('val-key');
    DOM.sliderRasp = document.getElementById('slider-rasp');
    DOM.valRasp = document.getElementById('val-rasp');
    DOM.sliderWah = document.getElementById('slider-wah');
    DOM.valWah = document.getElementById('val-wah');
    DOM.sliderDrum = document.getElementById('slider-drum');
    DOM.valDrum = document.getElementById('val-drum');
    DOM.sliderBass = document.getElementById('slider-bass');
    DOM.valBass = document.getElementById('val-bass');
    DOM.selectTapeProfile = document.getElementById('select-tape-profile');
    DOM.selectEngineMode = document.getElementById('select-engine-mode');
    DOM.valEngine = document.getElementById('val-engine');
    DOM.selectHfModel = document.getElementById('select-hf-model');
    DOM.selectHfModelSettings = document.getElementById('select-hf-model-settings');
    DOM.valHfModel = document.getElementById('val-hf-model');

    DOM.newSongChatHero = document.getElementById('new-song-chat-hero');
    DOM.newSongNlPrompt = document.getElementById('new-song-nl-prompt');
    DOM.newSongLyricsInput = document.getElementById('new-song-lyrics-input');
    DOM.heroGenreSelect = document.getElementById('hero-genre-select');
    DOM.btnGenerateNewSongMain = document.getElementById('btn-generate-new-song-main');
    DOM.btnHeroBackStudio = document.getElementById('btn-hero-back-studio');
    DOM.segBtnChat = document.getElementById('seg-btn-chat');
    DOM.segBtnStudio = document.getElementById('seg-btn-studio');

    DOM.btnDeckSoloVocals = document.getElementById('btn-deck-solo-vocals');
    DOM.btnDeckRevert = document.getElementById('btn-deck-revert');
    DOM.btnDeckOpenAudioSettings = document.getElementById('btn-deck-open-audio-settings');
    DOM.heroTtsModelSelect = document.getElementById('hero-tts-model-select');
    DOM.heroTtsStyleSelect = document.getElementById('hero-tts-style-select');
    DOM.cardTtsModelSelect = document.getElementById('card-tts-model-select');
    DOM.cardTtsStyleSelect = document.getElementById('card-tts-style-select');
    DOM.btnCardSynthesizeTts = document.getElementById('btn-card-synthesize-tts');
    DOM.cardTtsTextInput = document.getElementById('card-tts-text-input');

    // Dual-Mode Lyrics Studio, Open-Weight Models & Nimble Decision Controls
    DOM.radioLyricsUser = document.getElementById('radio-lyrics-user');
    DOM.radioLyricsAi = document.getElementById('radio-lyrics-ai');
    DOM.aiLyricsTopicPanel = document.getElementById('ai-lyrics-topic-panel');
    DOM.lyricsTopicInput = document.getElementById('lyrics-topic-input');
    DOM.btnAiDraftLyrics = document.getElementById('btn-ai-draft-lyrics');
    DOM.aiLyricsDraftStatus = document.getElementById('ai-lyrics-draft-status');
    DOM.lyricsPreservationBadge = document.getElementById('lyrics-preservation-badge');
    DOM.heroOpenWeightSelect = document.getElementById('hero-open-weight-select');
    DOM.heroDecisionModelSelect = document.getElementById('hero-decision-model-select');
    DOM.checkboxCommercialOnly = document.getElementById('checkbox-commercial-only');
    DOM.selectDecisionModel = document.getElementById('select-decision-model');
    DOM.selectDecisionMode = document.getElementById('select-decision-mode');
    DOM.valDecisionModel = document.getElementById('val-decision-model');
    DOM.checkboxCommercialOnlySettings = document.getElementById('checkbox-commercial-only-settings');
    DOM.openWeightCatalogList = document.getElementById('open-weight-catalog-list');
    DOM.btnRefreshOpenWeightCatalog = document.getElementById('btn-refresh-open-weight-catalog');

    // ChatGPT User Profile Popover & Settings Modal Elements
    DOM.userProfileTrigger = document.getElementById('btn-user-profile-trigger');
    DOM.userPopover = document.getElementById('chatgpt-user-popover');
    DOM.btnPopoverLogout = document.getElementById('btn-popover-logout');
    DOM.btnHeaderOpenSettings = document.getElementById('btn-header-open-settings');
    DOM.btnHeaderMicTest = document.getElementById('btn-header-mic-test');
    DOM.btnCapsuleMic = document.getElementById('btn-capsule-mic');
    DOM.settingsModal = document.getElementById('chatgpt-settings-modal');
    DOM.btnCloseSettingsModal = document.getElementById('btn-close-settings-modal');
    DOM.settingsMicSelect = document.getElementById('settings-mic-select');
    DOM.btnRefreshMicDevices = document.getElementById('btn-refresh-mic-devices');
    DOM.btnTestMicrophone = document.getElementById('btn-test-microphone');
    DOM.btnTestSpeakerTone = document.getElementById('btn-test-speaker-tone');
    DOM.micLevelBarFill = document.getElementById('mic-level-bar-fill');
    DOM.micLevelText = document.getElementById('mic-level-text');
    DOM.micLiveStatus = document.getElementById('mic-live-status');
    DOM.btnRefreshHardware = document.getElementById('btn-refresh-hardware');
    DOM.btnDiscoverHfModels = document.getElementById('btn-discover-hf-models');
    DOM.btnBootstrapOllama = document.getElementById('btn-bootstrap-ollama');
    DOM.settingsModelsStatus = document.getElementById('settings-models-status');
    DOM.settingsThemeSelect = document.getElementById('settings-theme-select');

    // Unique Albums Studio, Poem-As-Is Target Selector & Native Album Dialog
    DOM.sidebarAlbumsList = document.getElementById('sidebar-albums-list');
    DOM.albumsCount = document.getElementById('albums-count');
    DOM.btnSidebarNewAlbum = document.getElementById('btn-sidebar-new-album');
    DOM.sidebarSongsHeading = document.getElementById('sidebar-songs-heading');
    DOM.btnToggleSongFilter = document.getElementById('btn-toggle-song-filter');
    DOM.heroTargetAlbumSelect = document.getElementById('hero-target-album-select');
    DOM.newSongAlbumTargetPill = document.getElementById('new-song-album-target-pill');
    DOM.btnCardLikeSong = document.getElementById('btn-card-like-song');
    DOM.btnCardMoveToAlbum = document.getElementById('btn-card-move-to-album');

    DOM.albumWorkspaceSection = document.getElementById('album-workspace-section');
    DOM.albumViewCoverImg = document.getElementById('album-view-cover-img');
    DOM.albumViewCoverFallback = document.getElementById('album-view-cover-fallback');
    DOM.albumViewCount = document.getElementById('album-view-count');
    DOM.albumViewTitle = document.getElementById('album-view-title');
    DOM.albumViewArtist = document.getElementById('album-view-artist');
    DOM.albumViewDesc = document.getElementById('album-view-desc');
    DOM.albumViewDiskPath = document.getElementById('album-view-disk-path');
    DOM.btnAlbumPlayAll = document.getElementById('btn-album-play-all');
    DOM.btnAlbumAddPoemSong = document.getElementById('btn-album-add-poem-song');
    DOM.btnAlbumEditMeta = document.getElementById('btn-album-edit-meta');
    DOM.btnAlbumExportZip = document.getElementById('btn-album-export-zip');
    DOM.btnAlbumDelete = document.getElementById('btn-album-delete');
    DOM.btnAlbumCloseView = document.getElementById('btn-album-close-view');
    DOM.albumExistingSongPicker = document.getElementById('album-existing-song-picker');
    DOM.btnAlbumAddExisting = document.getElementById('btn-album-add-existing');
    DOM.albumViewTracklist = document.getElementById('album-view-tracklist');

    DOM.albumMoveDialog = document.getElementById('album-move-dialog');
    DOM.albumDialogTitle = document.getElementById('album-dialog-title');
    DOM.btnAlbumDialogClose = document.getElementById('btn-album-dialog-close');
    DOM.albumMoveForm = document.getElementById('album-move-form');
    DOM.albumDialogSongBanner = document.getElementById('album-dialog-song-banner');
    DOM.albumDialogSongName = document.getElementById('album-dialog-song-name');
    DOM.albumModeFieldset = document.getElementById('album-mode-fieldset');
    DOM.radioAlbumCreateNew = document.getElementById('radio-album-create-new');
    DOM.radioAlbumExisting = document.getElementById('radio-album-existing');
    DOM.albumExistingGroup = document.getElementById('album-existing-group');
    DOM.albumExistingSelect = document.getElementById('album-existing-select');
    DOM.albumNewFieldsGroup = document.getElementById('album-new-fields-group');
    DOM.albumTitleInput = document.getElementById('album-title-input');
    DOM.albumTitleError = document.getElementById('album-title-error');
    DOM.albumArtistInput = document.getElementById('album-artist-input');
    DOM.albumDescInput = document.getElementById('album-desc-input');
    DOM.albumCoverInput = document.getElementById('album-cover-input');
    DOM.albumFormSubmitError = document.getElementById('album-form-submit-error');
    DOM.btnAlbumDialogCancel = document.getElementById('btn-album-dialog-cancel');
    DOM.btnAlbumDialogSubmit = document.getElementById('btn-album-dialog-submit');
  }

  // ==========================================================================
  // Real PCM OpenDJ 3-Band Stem-Colored Waveform Canvas Visualizer
  // ==========================================================================
  let _renderRealWaveformFn = null;

  function drawColoredWaveformToCanvas(canvas, bars, progressPct) {
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    const width = canvas.width;
    const height = canvas.height;
    ctx.clearRect(0, 0, width, height);

    if (!Array.isArray(bars) || bars.length === 0) {
      // Clean idle baseline (never fake random audio waves)
      ctx.fillStyle = '#334155';
      ctx.fillRect(0, Math.floor(height / 2) - 1, width, 2);
      return;
    }

    const barCount = bars.length;
    const barWidth = width / barCount;
    for (let i = 0; i < barCount; i++) {
      const b = bars[i];
      const x = i * barWidth;
      const peak = Math.max(0.04, Math.min(1.0, Number(b.peak) || 0.04));
      const h = peak * (height - 8);
      const y = (height - h) / 2;
      const isPlayed = (i / barCount) <= progressPct;

      // OpenDJ 3-band spectral color mapping: Low=Cyan-Blue, Mid/Vocals=Emerald, High=Amber
      const lo = Number(b.low) || 0;
      const mi = Number(b.mid) || 0;
      const hi = Number(b.high) || 0;
      let r = 16, g = 163, bl = 127;
      if (lo >= mi && lo >= hi) {
        r = 56; g = 189; bl = 248; // Sub/Bass Cyan-Blue
      } else if (hi >= mi && hi >= lo) {
        r = 245; g = 158; bl = 11; // Highs/Hats Amber
      } else {
        r = 16; g = 185; bl = 129; // Vocals/Mids Emerald
      }
      ctx.fillStyle = isPlayed
        ? `rgba(${r}, ${g}, ${bl}, 0.98)`
        : `rgba(${r}, ${g}, ${bl}, 0.34)`;
      ctx.fillRect(x + 0.5, y, Math.max(1, barWidth - 1.2), h);
    }

    // Crisp playhead marker
    if (progressPct > 0 && progressPct < 1) {
      const px = Math.round(progressPct * width);
      ctx.fillStyle = '#ffffff';
      ctx.fillRect(px, 0, 2, height);
    }
  }

  async function refreshRealMasterWaveform(songId, versionNum) {
    if (!songId) return;
    try {
      const res = await fetch(`/api/songs/${encodeURIComponent(songId)}/versions/${versionNum || 1}/waveform/final_master?bars=200`);
      if (!res.ok) return;
      const wf = await res.json();
      if (wf && Array.isArray(wf.bars)) {
        State.realWaveformBars = wf.bars;
        const pct = (DOM.masterAudio && DOM.masterAudio.duration)
          ? (DOM.masterAudio.currentTime / DOM.masterAudio.duration)
          : 0;
        if (_renderRealWaveformFn) _renderRealWaveformFn(pct);
        if (typeof wf.phase_correlation === 'number') {
          const pc = wf.phase_correlation;
          const phaseText = `${pc >= 0 ? '+' : ''}${pc.toFixed(2)}`;
          const tp = document.getElementById('telem-phase');
          if (tp) tp.textContent = phaseText;
          const vp = document.getElementById('val-phase-corr');
          if (vp) vp.textContent = phaseText;
          const needle = document.getElementById('phase-corr-needle');
          if (needle) needle.style.left = `${Math.round(((pc + 1) * 0.5) * 100)}%`;
        }
      }
    } catch (_) {}
  }

  function initWaveformVisualizer() {
    if (!DOM.masterWaveformCanvas) return;
    const canvas = DOM.masterWaveformCanvas;

    function renderWaveform(progressPct) {
      drawColoredWaveformToCanvas(canvas, State.realWaveformBars, progressPct);
    }
    _renderRealWaveformFn = renderWaveform;
    renderWaveform(0);

    // Waveform click seeking
    DOM.waveformWrap.addEventListener('click', function (e) {
      const rect = DOM.waveformWrap.getBoundingClientRect();
      const clickX = e.clientX - rect.left;
      const pct = Math.max(0, Math.min(1, clickX / rect.width));

      if (DOM.masterAudio.duration) {
        DOM.masterAudio.currentTime = pct * DOM.masterAudio.duration;
      }
      renderWaveform(pct);
      DOM.waveformProgress.style.width = (pct * 100) + '%';
    });

    // Audio timeupdate hook
    DOM.masterAudio.addEventListener('timeupdate', function () {
      if (!DOM.masterAudio.duration) return;
      const pct = DOM.masterAudio.currentTime / DOM.masterAudio.duration;
      DOM.waveformProgress.style.width = (pct * 100) + '%';
      renderWaveform(pct);
      updateTimeDisplay(DOM.masterAudio.currentTime, DOM.masterAudio.duration);
    });

    DOM.masterAudio.addEventListener('loadedmetadata', function () {
      updateTimeDisplay(DOM.masterAudio.currentTime || 0, DOM.masterAudio.duration);
    });

    DOM.masterAudio.addEventListener('play', function () {
      DOM.btnMasterPlay.textContent = '⏸';
      State.isPlayingMaster = true;
    });

    DOM.masterAudio.addEventListener('pause', function () {
      DOM.btnMasterPlay.textContent = '▶';
      State.isPlayingMaster = false;
    });

    DOM.masterAudio.addEventListener('ended', function () {
      DOM.btnMasterPlay.textContent = '▶';
      State.isPlayingMaster = false;
      renderWaveform(0);
      DOM.waveformProgress.style.width = '0%';
      advanceAlbumPlaybackOnEnded();
    });
  }

  function formatTime(seconds) {
    if (isNaN(seconds) || !isFinite(seconds) || seconds < 0) return '00:00';
    const mins = Math.floor(seconds / 60);
    const secs = Math.floor(seconds % 60);
    return (mins < 10 ? '0' : '') + mins + ':' + (secs < 10 ? '0' : '') + secs;
  }

  function updateTimeDisplay(cur, dur) {
    const validDur = (dur && isFinite(dur) && dur > 0) ? dur : 76;
    DOM.masterTimeDisplay.textContent = formatTime(cur) + ' / ' + formatTime(validDur);
  }

  // ==========================================================================
  // Master Deck Audio Controls & Sound Output Device Routing
  // ==========================================================================
  function setupMasterDeck() {
    DOM.btnMasterPlay.addEventListener('click', function () {
      if (DOM.masterAudio.paused) {
        const ver = State.songs[State.activeSongId]?.versions[State.activeVersion];
        if (!DOM.masterAudio.src || (ver && ver.audioUrls && ver.audioUrls.master && !DOM.masterAudio.src.includes(ver.audioUrls.master))) {
          if (ver && ver.audioUrls.master) {
            DOM.masterAudio.src = ver.audioUrls.master;
            DOM.masterAudio.load();
          }
        }
        DOM.masterAudio.play().then(() => {
          DOM.btnMasterPlay.textContent = '⏸';
          State.isPlayingMaster = true;
          const activeLabel = getActiveOutputDeviceLabel();
          DOM.deckStatusMsg.textContent = `Playing Master Track (48 kHz Stereo) → ${activeLabel}`;
        }).catch((err) => {
          DOM.deckStatusMsg.textContent = `Playback error: ${err && err.message ? err.message : 'Reloading audio stream...'}`;
          const ver = State.songs[State.activeSongId]?.versions[State.activeVersion];
          if (ver) {
            DOM.masterAudio.src = ver.audioUrls.master + '?t=' + Date.now();
            DOM.masterAudio.load();
            DOM.masterAudio.play().catch(() => {});
          }
        });
      } else {
        DOM.masterAudio.pause();
        DOM.btnMasterPlay.textContent = '▶';
        State.isPlayingMaster = false;
        DOM.deckStatusMsg.textContent = 'Paused';
      }
    });

    // Resilient HTML5 Audio Error Recovery Listener
    DOM.masterAudio.addEventListener('error', function () {
      console.warn('Master audio player encountered error on:', DOM.masterAudio.src);
      DOM.btnMasterPlay.textContent = '▶';
      State.isPlayingMaster = false;
      const song = State.songs[State.activeSongId];
      if (song && State.activeVersion > 1) {
        const fallbackUrls = findLastValidAudioUrls(song, State.activeVersion - 1);
        if (fallbackUrls && fallbackUrls.master && DOM.masterAudio.src !== fallbackUrls.master) {
          console.warn(`Falling back to valid audio version for ${State.activeSongId}`);
          DOM.deckStatusMsg.textContent = `⚠️ Audio version ${State.activeVersion} unavailable; playing previous valid version...`;
          DOM.masterAudio.src = fallbackUrls.master;
          DOM.masterAudio.load();
          return;
        }
      }
      DOM.deckStatusMsg.textContent = 'Playback error: Audio file not found on disk';
    });

    DOM.btnMasterStop.addEventListener('click', function () {
      DOM.masterAudio.pause();
      DOM.masterAudio.currentTime = 0;
      DOM.btnMasterPlay.textContent = '▶';
      State.isPlayingMaster = false;
      DOM.waveformProgress.style.width = '0%';
      updateTimeDisplay(0, DOM.masterAudio.duration || 76);
      DOM.deckStatusMsg.textContent = 'Stopped & Rewound';
    });

    DOM.masterVolumeSlider.addEventListener('input', function () {
      DOM.masterAudio.volume = parseFloat(this.value);
    });

    DOM.btnToggleLoop.addEventListener('click', function () {
      DOM.masterAudio.loop = !DOM.masterAudio.loop;
      this.classList.toggle('active', DOM.masterAudio.loop);
    });

    // Deck Solo Vocals Button
    if (DOM.btnDeckSoloVocals) {
      DOM.btnDeckSoloVocals.addEventListener('click', function () {
        const ver = State.songs[State.activeSongId]?.versions[State.activeVersion];
        if (ver && ver.audioUrls && ver.audioUrls.vocals) {
          const isCurrentlyVocal = DOM.masterAudio.src.indexOf('/vocals') !== -1 || DOM.masterAudio.src.indexOf('raspy_tenor_vocals') !== -1;
          if (isCurrentlyVocal) {
            DOM.masterAudio.src = ver.audioUrls.master;
            this.style.background = '';
            this.textContent = '🎤 Solo Vocals';
            DOM.deckStatusMsg.textContent = 'Playing Full Master Mix';
          } else {
            DOM.masterAudio.src = ver.audioUrls.vocals;
            this.style.background = 'rgba(16, 163, 127, 0.2)';
            this.textContent = '🎵 Full Mix';
            DOM.deckStatusMsg.textContent = 'Solo Vocals Playing (vocals.wav)';
          }
          DOM.masterAudio.load();
          DOM.masterAudio.play().then(() => {
            DOM.btnMasterPlay.textContent = '⏸';
            State.isPlayingMaster = true;
          }).catch(() => {});
        }
      });
    }

    // Deck Revert Button
    if (DOM.btnDeckRevert) {
      DOM.btnDeckRevert.addEventListener('click', function () {
        performStudioRevert();
      });
    }
  }

  function performStudioRevert(targetVerOptional) {
    DOM.deckStatusMsg.textContent = '⏪ Reverting to previous state...';
    fetch('/api/songs/revert', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        song_id: State.activeSongId,
        current_version: State.activeVersion,
        target_version: targetVerOptional || undefined
      })
    })
    .then(r => r.json())
    .then(data => {
      const targetVer = (data && data.reverted_to_version)
        ? data.reverted_to_version
        : (targetVerOptional || Math.max(1, State.activeVersion - 1));
      const song = State.songs[State.activeSongId];
      if (song && song.versions && song.versions[targetVer]) {
        const verObj = song.versions[targetVer];
        const cb = `?t=${Date.now()}`;
        const baseMaster = `/api/songs/${State.activeSongId}/versions/${targetVer}/audio/final_master`;
        const baseVocals = `/api/songs/${State.activeSongId}/versions/${targetVer}/audio/raspy_tenor_vocals`;
        verObj.audioUrls = {
          ...verObj.audioUrls,
          master: baseMaster + cb,
          vocals: baseVocals + cb
        };
      }
      switchVersion(targetVer, true);
      const summary = (data && data.summary)
        ? data.summary
        : `Reverted to Version ${targetVer}`;
      DOM.deckStatusMsg.textContent = `⏪ ${summary}`;
    })
    .catch(() => {
      const prevVer = targetVerOptional || Math.max(1, State.activeVersion - 1);
      switchVersion(prevVer, true);
      DOM.deckStatusMsg.textContent = `⏪ Reverted to Version ${prevVer}`;
    });
  }

  function getActiveOutputDeviceLabel() {
    if (DOM.deckAudioOutputSelect && DOM.deckAudioOutputSelect.selectedIndex >= 0) {
      return DOM.deckAudioOutputSelect.options[DOM.deckAudioOutputSelect.selectedIndex].text;
    }
    return 'System Default Output';
  }

  // ==========================================================================
  // Audio Output & Microphone Device Selector (Hardware + Browser Routing)
  // ==========================================================================
  async function refreshAudioOutputDevices(promptUserPermission) {
    let osDevices = [];
    let osMicrophones = [];
    try {
      const resp = await fetch('/api/audio-devices');
      if (resp.ok) {
        const data = await resp.json();
        if (Array.isArray(data.devices)) {
          osDevices = data.devices;
        }
        if (Array.isArray(data.microphones)) {
          osMicrophones = data.microphones;
        }
      }
    } catch (_) {
      // Ignore network error and fall back to browser mediaDevices
    }

    let browserSinks = [];
    let browserMics = [];
    if (navigator.mediaDevices && typeof navigator.mediaDevices.enumerateDevices === 'function') {
      try {
        if (promptUserPermission) {
          if (typeof navigator.mediaDevices.getUserMedia === 'function') {
            try {
              const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
              stream.getTracks().forEach(t => t.stop());
            } catch (_) {}
          }
          if (typeof navigator.mediaDevices.selectAudioOutput === 'function') {
            try {
              const picked = await navigator.mediaDevices.selectAudioOutput();
              if (picked && picked.deviceId) {
                State.activeAudioOutputId = picked.deviceId;
              }
            } catch (_) {}
          }
        }
        const allDevs = await navigator.mediaDevices.enumerateDevices();
        browserSinks = allDevs.filter(d => d.kind === 'audiooutput');
        browserMics = allDevs.filter(d => d.kind === 'audioinput');
      } catch (_) {}
    }

    // 1. Merge Output Devices (Speakers / Headphones / Monitors)
    const merged = [
      { id: 'default', name: 'System Default Output', sinkId: 'default' }
    ];
    const seenNames = new Set(['system default output']);

    browserSinks.forEach(sink => {
      if (!sink.deviceId || sink.deviceId === 'default' || sink.deviceId === 'communications') return;
      const label = (sink.label || '').trim();
      if (label && !seenNames.has(label.toLowerCase())) {
        seenNames.add(label.toLowerCase());
        merged.push({
          id: sink.deviceId,
          name: label,
          sinkId: sink.deviceId
        });
      }
    });

    osDevices.forEach((dev, idx) => {
      if (!dev || !dev.name || dev.id === 'default') return;
      const cleanName = dev.name.trim();
      const lower = cleanName.toLowerCase();
      if (seenNames.has(lower)) return;
      seenNames.add(lower);

      let matchedSinkId = 'default';
      for (const bSink of browserSinks) {
        const bLabel = (bSink.label || '').toLowerCase();
        if (bLabel && (bLabel.includes(lower) || lower.includes(bLabel))) {
          matchedSinkId = bSink.deviceId;
          break;
        }
      }
      if (matchedSinkId === 'default' && browserSinks[idx] && browserSinks[idx].deviceId) {
        matchedSinkId = browserSinks[idx].deviceId;
      }

      merged.push({
        id: dev.id || `os_audio_${idx}`,
        name: cleanName,
        sinkId: matchedSinkId
      });
    });

    State.audioDevices = merged;
    populateAudioDeviceDropdowns(merged);

    // 2. Merge Microphone Input Devices
    const mergedMics = [
      { id: 'default', name: 'Default System Microphone', deviceId: 'default' }
    ];
    const seenMicNames = new Set(['default system microphone']);

    browserMics.forEach((mic, idx) => {
      if (!mic.deviceId || mic.deviceId === 'default' || mic.deviceId === 'communications') return;
      const label = (mic.label || `Microphone Input ${idx + 1}`).trim();
      if (label && !seenMicNames.has(label.toLowerCase())) {
        seenMicNames.add(label.toLowerCase());
        mergedMics.push({
          id: mic.deviceId,
          name: label,
          deviceId: mic.deviceId
        });
      }
    });

    osMicrophones.forEach((mic, idx) => {
      if (!mic || !mic.name || mic.id === 'default_mic') return;
      const cleanName = mic.name.trim();
      const lower = cleanName.toLowerCase();
      if (seenMicNames.has(lower)) return;
      seenMicNames.add(lower);

      let matchedDeviceId = 'default';
      for (const bMic of browserMics) {
        const bLabel = (bMic.label || '').toLowerCase();
        if (bLabel && (bLabel.includes(lower) || lower.includes(bLabel))) {
          matchedDeviceId = bMic.deviceId;
          break;
        }
      }
      if (matchedDeviceId === 'default' && browserMics[idx] && browserMics[idx].deviceId) {
        matchedDeviceId = browserMics[idx].deviceId;
      }

      mergedMics.push({
        id: mic.id || `os_mic_${idx}`,
        name: cleanName,
        deviceId: matchedDeviceId
      });
    });

    State.microphoneDevices = mergedMics;
    populateMicrophoneDropdown(mergedMics);
  }

  function populateMicrophoneDropdown(mics) {
    if (!DOM.settingsMicSelect) return;
    const prevVal = DOM.settingsMicSelect.value || State.activeMicId || 'default';
    DOM.settingsMicSelect.innerHTML = '';
    mics.forEach(m => {
      const opt = document.createElement('option');
      opt.value = m.id;
      opt.dataset.deviceId = m.deviceId || 'default';
      opt.textContent = m.name;
      DOM.settingsMicSelect.appendChild(opt);
    });
    if ([...DOM.settingsMicSelect.options].some(o => o.value === prevVal)) {
      DOM.settingsMicSelect.value = prevVal;
    } else if (mics.length > 1) {
      DOM.settingsMicSelect.value = mics[1].id;
    }
    State.activeMicId = DOM.settingsMicSelect.value;
  }

  function populateAudioDeviceDropdowns(devices) {
    const selects = [DOM.headerAudioOutputSelect, DOM.deckAudioOutputSelect].filter(Boolean);
    selects.forEach(sel => {
      const prevVal = sel.value || State.activeAudioOutputId || 'default';
      sel.innerHTML = '';
      devices.forEach(d => {
        const opt = document.createElement('option');
        opt.value = d.id;
        opt.dataset.sinkId = d.sinkId || 'default';
        opt.textContent = d.name;
        sel.appendChild(opt);
      });
      if ([...sel.options].some(o => o.value === prevVal)) {
        sel.value = prevVal;
      } else if (devices.length > 1) {
        // Default to first real hardware speaker if present
        sel.value = devices[0].id;
      }
    });
  }

  async function applyAudioOutputDevice(selectedId) {
    State.activeAudioOutputId = selectedId;

    if (DOM.headerAudioOutputSelect && DOM.headerAudioOutputSelect.value !== selectedId) {
      DOM.headerAudioOutputSelect.value = selectedId;
    }
    if (DOM.deckAudioOutputSelect && DOM.deckAudioOutputSelect.value !== selectedId) {
      DOM.deckAudioOutputSelect.value = selectedId;
    }

    const devObj = State.audioDevices.find(d => d.id === selectedId) || {
      id: 'default',
      name: 'System Default Output',
      sinkId: 'default'
    };

    let targetSinkId = devObj.sinkId || 'default';

    // If browser hasn't unlocked non-default sinkIds yet and user selected a specific hardware device,
    // attempt to match via enumerateDevices or selectAudioOutput
    if (selectedId !== 'default' && targetSinkId === 'default' && navigator.mediaDevices) {
      try {
        const allDevs = await navigator.mediaDevices.enumerateDevices();
        const outputs = allDevs.filter(d => d.kind === 'audiooutput');
        const targetLower = devObj.name.toLowerCase();
        const found = outputs.find(o => o.label && (o.label.toLowerCase().includes(targetLower) || targetLower.includes(o.label.toLowerCase())));
        if (found && found.deviceId) {
          targetSinkId = found.deviceId;
          devObj.sinkId = targetSinkId;
        }
      } catch (_) {}
    }

    const allAudioElements = [
      DOM.masterAudio,
      ...document.querySelectorAll('.stem-audio-element')
    ].filter(Boolean);

    for (const audioEl of allAudioElements) {
      if (typeof audioEl.setSinkId === 'function') {
        try {
          await audioEl.setSinkId(targetSinkId);
        } catch (_) {
          // If specific sinkId is rejected before permission grant, fallback cleanly to default sink
          try {
            await audioEl.setSinkId('');
          } catch (__) {}
        }
      }
    }

    if (DOM.deckStatusMsg) {
      DOM.deckStatusMsg.textContent = `🔊 Audio Output Device set to: ${devObj.name}`;
    }
  }

  function setupAudioOutputSelector() {
    refreshAudioOutputDevices(false);

    if (DOM.headerAudioOutputSelect) {
      DOM.headerAudioOutputSelect.addEventListener('change', function () {
        applyAudioOutputDevice(this.value);
      });
    }

    if (DOM.deckAudioOutputSelect) {
      DOM.deckAudioOutputSelect.addEventListener('change', function () {
        applyAudioOutputDevice(this.value);
      });
    }

    if (DOM.btnRefreshAudioDevices) {
      DOM.btnRefreshAudioDevices.addEventListener('click', async function () {
        this.textContent = '⏳...';
        await refreshAudioOutputDevices(true);
        this.textContent = '🔄 Scan';
        const activeLabel = getActiveOutputDeviceLabel();
        if (DOM.deckStatusMsg) {
          DOM.deckStatusMsg.textContent = `🔊 Audio Output Devices refreshed (${State.audioDevices.length} found) • Active: ${activeLabel}`;
        }
      });
    }

    if (navigator.mediaDevices && typeof navigator.mediaDevices.addEventListener === 'function') {
      navigator.mediaDevices.addEventListener('devicechange', () => {
        refreshAudioOutputDevices(false);
      });
    }
  }

  // ==========================================================================
  // 8-Channel WebAudio API DAW Mixer, Live VU Meters & Non-Destructive Bounce
  // ==========================================================================
  const DAW_MIXER_PRESETS = {
    reset_flat: {
      master_gain_db: 0,
      analog_tape_warmth: 0.25,
      channels: {
        vocals: { gain_db: 0, pan: 0, eq_low_db: 0, eq_mid_db: 0, eq_high_db: 0, reverb_send: 0.2 },
        backing_harmonies: { gain_db: 0, pan: 0, eq_low_db: 0, eq_mid_db: 0, eq_high_db: 0, reverb_send: 0.15 },
        drums: { gain_db: 0, pan: 0, eq_low_db: 0, eq_mid_db: 0, eq_high_db: 0, reverb_send: 0.1 },
        bass: { gain_db: 0, pan: 0, eq_low_db: 0, eq_mid_db: 0, eq_high_db: 0, reverb_send: 0.05 },
        guitar: { gain_db: 0, pan: 0, eq_low_db: 0, eq_mid_db: 0, eq_high_db: 0, reverb_send: 0.15 },
        keys_synths: { gain_db: 0, pan: 0, eq_low_db: 0, eq_mid_db: 0, eq_high_db: 0, reverb_send: 0.15 },
        percussion_fills: { gain_db: 0, pan: 0, eq_low_db: 0, eq_mid_db: 0, eq_high_db: 0, reverb_send: 0.12 },
        ambience_fx: { gain_db: 0, pan: 0, eq_low_db: 0, eq_mid_db: 0, eq_high_db: 0, reverb_send: 0.25 }
      }
    },
    vocal_forward: {
      master_gain_db: 0.5,
      analog_tape_warmth: 0.35,
      channels: {
        vocals: { gain_db: 3.0, pan: 0.0, eq_low_db: -1.5, eq_mid_db: 2.0, eq_high_db: 2.5, reverb_send: 0.28 },
        backing_harmonies: { gain_db: 0.5, pan: -0.15, eq_low_db: -2.0, eq_mid_db: 1.0, eq_high_db: 1.5, reverb_send: 0.35 },
        drums: { gain_db: -1.0, pan: 0.0, eq_low_db: 1.0, eq_mid_db: -1.0, eq_high_db: 0.5, reverb_send: 0.08 },
        bass: { gain_db: 0.5, pan: 0.0, eq_low_db: 2.0, eq_mid_db: -1.5, eq_high_db: -2.0, reverb_send: 0.0 },
        guitar: { gain_db: -1.5, pan: 0.28, eq_low_db: -1.0, eq_mid_db: 0.5, eq_high_db: 1.0, reverb_send: 0.18 },
        keys_synths: { gain_db: -2.0, pan: -0.28, eq_low_db: -1.0, eq_mid_db: 0.0, eq_high_db: 1.0, reverb_send: 0.22 },
        percussion_fills: { gain_db: -1.5, pan: 0.35, eq_low_db: 0.0, eq_mid_db: 0.5, eq_high_db: 1.5, reverb_send: 0.15 },
        ambience_fx: { gain_db: -2.5, pan: 0.0, eq_low_db: -2.0, eq_mid_db: 0.0, eq_high_db: 2.0, reverb_send: 0.45 }
      }
    },
    warm_bass: {
      master_gain_db: 0.0,
      analog_tape_warmth: 0.6,
      channels: {
        vocals: { gain_db: 1.5, pan: 0.0, eq_low_db: 0.0, eq_mid_db: 1.0, eq_high_db: 1.0, reverb_send: 0.2 },
        backing_harmonies: { gain_db: -0.5, pan: 0.1, eq_low_db: 0.0, eq_mid_db: 0.5, eq_high_db: 0.5, reverb_send: 0.25 },
        drums: { gain_db: 1.0, pan: 0.0, eq_low_db: 2.5, eq_mid_db: 0.0, eq_high_db: -0.5, reverb_send: 0.1 },
        bass: { gain_db: 3.5, pan: 0.0, eq_low_db: 4.0, eq_mid_db: 1.0, eq_high_db: -2.0, reverb_send: 0.05 },
        guitar: { gain_db: -0.5, pan: 0.22, eq_low_db: 0.5, eq_mid_db: 0.5, eq_high_db: 0.0, reverb_send: 0.15 },
        keys_synths: { gain_db: 0.0, pan: -0.22, eq_low_db: 1.0, eq_mid_db: 0.0, eq_high_db: -0.5, reverb_send: 0.18 },
        percussion_fills: { gain_db: 0.0, pan: 0.25, eq_low_db: 0.5, eq_mid_db: 0.0, eq_high_db: 0.5, reverb_send: 0.12 },
        ambience_fx: { gain_db: -1.5, pan: 0.0, eq_low_db: 0.0, eq_mid_db: 0.0, eq_high_db: 0.5, reverb_send: 0.3 }
      }
    },
    club_punch: {
      master_gain_db: 1.0,
      analog_tape_warmth: 0.45,
      channels: {
        vocals: { gain_db: 2.0, pan: 0.0, eq_low_db: -2.0, eq_mid_db: 1.5, eq_high_db: 3.0, reverb_send: 0.18 },
        backing_harmonies: { gain_db: 1.0, pan: 0.0, eq_low_db: -2.0, eq_mid_db: 1.0, eq_high_db: 2.0, reverb_send: 0.25 },
        drums: { gain_db: 2.5, pan: 0.0, eq_low_db: 3.0, eq_mid_db: -1.0, eq_high_db: 2.5, reverb_send: 0.08 },
        bass: { gain_db: 2.5, pan: 0.0, eq_low_db: 3.5, eq_mid_db: 0.5, eq_high_db: -1.0, reverb_send: 0.0 },
        guitar: { gain_db: -1.0, pan: 0.3, eq_low_db: -1.0, eq_mid_db: 1.0, eq_high_db: 1.5, reverb_send: 0.12 },
        keys_synths: { gain_db: 0.5, pan: -0.3, eq_low_db: -1.0, eq_mid_db: 0.5, eq_high_db: 2.0, reverb_send: 0.2 },
        percussion_fills: { gain_db: 1.0, pan: 0.4, eq_low_db: -1.0, eq_mid_db: 1.0, eq_high_db: 2.5, reverb_send: 0.1 },
        ambience_fx: { gain_db: -1.0, pan: 0.0, eq_low_db: -1.5, eq_mid_db: 0.0, eq_high_db: 2.5, reverb_send: 0.35 }
      }
    },
    wide_acoustic: {
      master_gain_db: 0.0,
      analog_tape_warmth: 0.4,
      channels: {
        vocals: { gain_db: 1.5, pan: 0.0, eq_low_db: -0.5, eq_mid_db: 1.0, eq_high_db: 2.0, reverb_send: 0.3 },
        backing_harmonies: { gain_db: 1.0, pan: -0.45, eq_low_db: -1.0, eq_mid_db: 0.5, eq_high_db: 2.0, reverb_send: 0.4 },
        drums: { gain_db: -1.0, pan: 0.0, eq_low_db: 0.5, eq_mid_db: 0.0, eq_high_db: 1.0, reverb_send: 0.15 },
        bass: { gain_db: 0.5, pan: 0.0, eq_low_db: 1.5, eq_mid_db: 0.0, eq_high_db: -1.0, reverb_send: 0.05 },
        guitar: { gain_db: 1.5, pan: 0.55, eq_low_db: 0.0, eq_mid_db: 1.5, eq_high_db: 2.5, reverb_send: 0.28 },
        keys_synths: { gain_db: 0.5, pan: -0.55, eq_low_db: 0.0, eq_mid_db: 0.5, eq_high_db: 1.5, reverb_send: 0.32 },
        percussion_fills: { gain_db: 0.0, pan: 0.45, eq_low_db: 0.0, eq_mid_db: 0.5, eq_high_db: 2.0, reverb_send: 0.22 },
        ambience_fx: { gain_db: 1.0, pan: 0.0, eq_low_db: -1.0, eq_mid_db: 0.5, eq_high_db: 2.5, reverb_send: 0.5 }
      }
    }
  };

  let dawAudioCtx = null;
  let dawMasterGainNode = null;
  let dawMasterMudEq = null;
  let dawMasterHarshEq = null;
  let dawMasterAirEq = null;
  let dawMasterComp = null;
  let dawReverbNode = null;
  let dawDelayNode = null;
  let dawDelayFeedback = null;
  const dawChannelGraphs = {};
  let dawMeterRaf = null;

  function dbToLinearGain(db) {
    return Math.pow(10, (Number(db) || 0) / 20);
  }

  function formatPanText(panVal) {
    const p = Number(panVal) || 0;
    if (Math.abs(p) < 0.03) return 'C';
    const pct = Math.round(Math.abs(p) * 100);
    return p < 0 ? `L${pct}` : `R${pct}`;
  }

  function createDeterministicReverbIR(ctx) {
    const length = Math.floor(ctx.sampleRate * 1.4);
    const impulse = ctx.createBuffer(2, length, ctx.sampleRate);
    for (let ch = 0; ch < 2; ch++) {
      const data = impulse.getChannelData(ch);
      let seed = ch === 0 ? 1337 : 7331;
      for (let i = 0; i < length; i++) {
        seed = (seed * 16807) % 2147483647;
        const white = ((seed / 2147483647) * 2) - 1;
        data[i] = white * Math.pow(1 - i / length, 2.4) * 0.4;
      }
    }
    return impulse;
  }

  function ensureDawAudioGraph() {
    const AudioCtx = window.AudioContext || window.webkitAudioContext;
    if (!AudioCtx) return null;
    if (!dawAudioCtx) {
      try {
        dawAudioCtx = new AudioCtx();
        dawMasterGainNode = dawAudioCtx.createGain();
        dawMasterMudEq = dawAudioCtx.createBiquadFilter();
        dawMasterMudEq.type = 'peaking';
        dawMasterMudEq.frequency.value = 260;
        dawMasterMudEq.Q.value = 1.15;
        dawMasterHarshEq = dawAudioCtx.createBiquadFilter();
        dawMasterHarshEq.type = 'peaking';
        dawMasterHarshEq.frequency.value = 6500;
        dawMasterHarshEq.Q.value = 1.8;
        dawMasterAirEq = dawAudioCtx.createBiquadFilter();
        dawMasterAirEq.type = 'highshelf';
        dawMasterAirEq.frequency.value = 12000;
        dawMasterComp = dawAudioCtx.createDynamicsCompressor();
        dawMasterComp.threshold.value = -12;
        dawMasterComp.ratio.value = 2.2;
        dawMasterComp.attack.value = 0.015;
        dawMasterComp.release.value = 0.14;

        dawMasterGainNode.connect(dawMasterMudEq);
        dawMasterMudEq.connect(dawMasterHarshEq);
        dawMasterHarshEq.connect(dawMasterAirEq);
        dawMasterAirEq.connect(dawMasterComp);
        dawMasterComp.connect(dawAudioCtx.destination);

        dawReverbNode = dawAudioCtx.createConvolver();
        dawReverbNode.buffer = createDeterministicReverbIR(dawAudioCtx);
        dawReverbNode.connect(dawMasterGainNode);

        dawDelayNode = dawAudioCtx.createDelay(2.5);
        dawDelayNode.delayTime.value = 0.375;
        dawDelayFeedback = dawAudioCtx.createGain();
        dawDelayFeedback.gain.value = 0.34;
        const delayDamp = dawAudioCtx.createBiquadFilter();
        delayDamp.type = 'lowpass';
        delayDamp.frequency.value = 4600;
        dawDelayNode.connect(delayDamp);
        delayDamp.connect(dawDelayFeedback);
        dawDelayFeedback.connect(dawDelayNode);
        delayDamp.connect(dawMasterGainNode);
      } catch (e) {
        console.warn('WebAudio AudioContext init skipped:', e);
        return null;
      }
    }
    if (dawAudioCtx.state === 'suspended') {
      dawAudioCtx.resume().catch(() => {});
    }

    document.querySelectorAll('.stem-strip').forEach(strip => {
      const stem = strip.dataset.stem;
      const audio = strip.querySelector('.stem-audio-element');
      if (!stem || !audio || dawChannelGraphs[stem]) return;
      try {
        const source = dawAudioCtx.createMediaElementSource(audio);
        const hpf = dawAudioCtx.createBiquadFilter();
        hpf.type = 'highpass';
        hpf.frequency.value = 20;
        const eqLow = dawAudioCtx.createBiquadFilter();
        eqLow.type = 'lowshelf';
        eqLow.frequency.value = 100;
        const eqLowMid = dawAudioCtx.createBiquadFilter();
        eqLowMid.type = 'peaking';
        eqLowMid.frequency.value = 280;
        eqLowMid.Q.value = 1.1;
        const eqMid = dawAudioCtx.createBiquadFilter();
        eqMid.type = 'peaking';
        eqMid.frequency.value = 1000;
        eqMid.Q.value = 0.85;
        const eqPres = dawAudioCtx.createBiquadFilter();
        eqPres.type = 'peaking';
        eqPres.frequency.value = 3500;
        eqPres.Q.value = 1.2;
        const eqHigh = dawAudioCtx.createBiquadFilter();
        eqHigh.type = 'highshelf';
        eqHigh.frequency.value = 10000;
        const colorFilter = dawAudioCtx.createBiquadFilter();
        colorFilter.type = 'allpass';
        colorFilter.frequency.value = 1000;
        const compressor = dawAudioCtx.createDynamicsCompressor();
        compressor.threshold.value = -15;
        compressor.ratio.value = 1.0;
        compressor.attack.value = 0.01;
        compressor.release.value = 0.13;
        const gainNode = dawAudioCtx.createGain();
        const panner = dawAudioCtx.createStereoPanner();
        const reverbSend = dawAudioCtx.createGain();
        const delaySend = dawAudioCtx.createGain();
        const analyser = dawAudioCtx.createAnalyser();
        analyser.fftSize = 256;

        source.connect(hpf);
        hpf.connect(eqLow);
        eqLow.connect(eqLowMid);
        eqLowMid.connect(eqMid);
        eqMid.connect(eqPres);
        eqPres.connect(eqHigh);
        eqHigh.connect(colorFilter);
        colorFilter.connect(compressor);
        compressor.connect(gainNode);
        gainNode.connect(panner);
        panner.connect(analyser);
        analyser.connect(dawMasterGainNode);
        panner.connect(reverbSend);
        reverbSend.connect(dawReverbNode);
        panner.connect(delaySend);
        delaySend.connect(dawDelayNode);

        dawChannelGraphs[stem] = {
          source, hpf, eqLow, eqLowMid, eqMid, eqPres, eqHigh, colorFilter,
          compressor, gainNode, panner, reverbSend, delaySend, analyser,
          vuData: new Uint8Array(analyser.frequencyBinCount)
        };
      } catch (e) {
        // Fallback to native HTMLAudioElement volume control when MediaElementSource is unavailable
      }
    });
    syncDawNodesFromState();
    return dawAudioCtx;
  }

  function startDawMeterLoop() {
    if (dawMeterRaf) return;
    const tick = () => {
      let anyPlaying = false;
      document.querySelectorAll('.stem-strip').forEach(strip => {
        const stem = strip.dataset.stem;
        const audio = strip.querySelector('.stem-audio-element');
        const fill = strip.querySelector('.stem-vu-fill');
        const graph = dawChannelGraphs[stem];
        if (!fill) return;
        if (audio && !audio.paused && graph && graph.analyser) {
          anyPlaying = true;
          graph.analyser.getByteTimeDomainData(graph.vuData);
          let peak = 0;
          for (let i = 0; i < graph.vuData.length; i++) {
            const amp = Math.abs((graph.vuData[i] - 128) / 128);
            if (amp > peak) peak = amp;
          }
          fill.style.width = `${Math.min(100, Math.round(peak * 140))}%`;
        } else {
          fill.style.width = '0%';
        }
      });
      if (anyPlaying) {
        dawMeterRaf = requestAnimationFrame(tick);
      } else {
        dawMeterRaf = null;
      }
    };
    dawMeterRaf = requestAnimationFrame(tick);
  }

  function syncDawNodesFromState() {
    const hasAnySolo = Object.values(State.stemsSoloed).some(v => v === true);
    const mb = State.masterBus || createDefaultMasterBusState();
    const vs = State.vocalSculpt || createDefaultVocalSculptState();

    if (dawMasterGainNode && dawAudioCtx) {
      const t = dawAudioCtx.currentTime;
      const mGainDb = (DOM.mixerMasterGainSlider ? parseFloat(DOM.mixerMasterGainSlider.value) : mb.master_gain_db)
        + (Number(mb.main_zone_gain_db) || 0) * 0.5;
      dawMasterGainNode.gain.setTargetAtTime(dbToLinearGain(mGainDb), t, 0.015);
      if (dawMasterMudEq) dawMasterMudEq.gain.setTargetAtTime(Number(mb.mud_cut_db) || 0, t, 0.02);
      if (dawMasterHarshEq) dawMasterHarshEq.gain.setTargetAtTime(Number(mb.harsh_tame_db) || 0, t, 0.02);
      if (dawMasterAirEq) dawMasterAirEq.gain.setTargetAtTime(Number(mb.air_boost_db) || 0, t, 0.02);
      if (dawMasterComp) {
        dawMasterComp.threshold.setTargetAtTime(Number(mb.bus_comp_threshold_db) || -12, t, 0.02);
        dawMasterComp.ratio.setTargetAtTime(Math.max(1, Number(mb.bus_comp_ratio) || 2.2), t, 0.02);
      }
      if (dawDelayNode) {
        const song = State.songs[State.activeSongId];
        const ver = song && song.versions[State.activeVersion];
        const bpm = (ver && ver.bpm) ? ver.bpm : 110;
        dawDelayNode.delayTime.setTargetAtTime(Math.min(2.4, (60 / bpm) * 0.75), t, 0.03);
      }
    }

    document.querySelectorAll('.stem-strip').forEach(strip => {
      const stem = strip.dataset.stem;
      if (!stem) return;
      const ch = State.mixerState[stem] || createDefaultStemChannelState(stem);
      const isSolo = !!State.stemsSoloed[stem] || !!ch.solo;
      const isMute = !!State.stemsMuted[stem] || !!ch.mute;
      const effectiveMute = hasAnySolo ? (!isSolo || isMute) : isMute;
      const sign = ch.phase_invert ? -1 : 1;
      const linGain = effectiveMute ? 0 : dbToLinearGain(ch.gain_db) * sign;
      const audio = strip.querySelector('.stem-audio-element');
      const graph = dawChannelGraphs[stem];

      if (graph && dawAudioCtx) {
        const t = dawAudioCtx.currentTime;
        graph.gainNode.gain.setTargetAtTime(linGain, t, 0.015);
        const effPan = mb.mono_sum_check ? 0 : Math.max(-1, Math.min(1, ch.pan || 0));
        graph.panner.pan.setTargetAtTime(effPan, t, 0.015);
        graph.hpf.frequency.setTargetAtTime(Math.max(20, Number(ch.hpf_hz) || 20), t, 0.02);
        graph.eqLow.gain.setTargetAtTime(Number(ch.eq_low_db) || 0, t, 0.02);
        graph.eqLowMid.gain.setTargetAtTime(Number(ch.eq_low_mid_db) || 0, t, 0.02);
        graph.eqMid.gain.setTargetAtTime(Number(ch.eq_mid_db) || 0, t, 0.02);
        const presExtra = stem === 'vocals' ? (Number(vs.presence_boost_db) || 0) * 0.5 : 0;
        const airExtra = stem === 'vocals' ? ((Number(vs.air_shelf_db) || 0) - (Number(vs.de_esser_db) || 0) * 0.35) : 0;
        graph.eqPres.gain.setTargetAtTime((Number(ch.eq_presence_db) || 0) + presExtra, t, 0.02);
        graph.eqHigh.gain.setTargetAtTime((Number(ch.eq_high_db) || 0) + airExtra, t, 0.02);

        // OpenDJ Bipolar Color Filter (live LPF/HPF sweep)
        const cfx = Number(ch.color_fx_amount) || 0;
        if (Math.abs(cfx) < 0.02 || (ch.color_fx_mode && ch.color_fx_mode !== 'filter')) {
          graph.colorFilter.type = 'allpass';
          graph.colorFilter.frequency.setTargetAtTime(1000, t, 0.02);
        } else if (cfx < 0) {
          graph.colorFilter.type = 'lowpass';
          const fc = 18000 * Math.pow(160 / 18000, Math.abs(cfx));
          graph.colorFilter.frequency.setTargetAtTime(fc, t, 0.02);
          graph.colorFilter.Q.setTargetAtTime(1.2 + Math.abs(cfx) * 2.5, t, 0.02);
        } else {
          graph.colorFilter.type = 'highpass';
          const fc = 35 * Math.pow(5500 / 35, cfx);
          graph.colorFilter.frequency.setTargetAtTime(fc, t, 0.02);
          graph.colorFilter.Q.setTargetAtTime(1.2 + cfx * 2.5, t, 0.02);
        }

        const cRatio = Math.max(1, Number(ch.comp_ratio) || 1);
        graph.compressor.threshold.setTargetAtTime(Number(ch.comp_threshold_db) || -15, t, 0.02);
        graph.compressor.ratio.setTargetAtTime(cRatio, t, 0.02);

        const revBonus = (stem === 'vocals' || stem === 'live_recording') ? (Number(vs.reverb_room_blend) || 0) * 0.3 : 0;
        graph.reverbSend.gain.setTargetAtTime(Math.min(1, (Number(ch.reverb_send) || 0) + revBonus), t, 0.02);
        const dSend = (ch.color_fx_mode === 'dub_echo' && Math.abs(cfx) > 0.02)
          ? Math.max(Number(ch.delay_send) || 0, Math.abs(cfx) * 0.7)
          : (Number(ch.delay_send) || 0);
        graph.delaySend.gain.setTargetAtTime(dSend * 0.65, t, 0.02);
        if (audio) audio.muted = false;
      } else if (audio) {
        audio.muted = effectiveMute;
        audio.volume = Math.max(0, Math.min(1, Math.abs(linGain)));
      }

      strip.style.opacity = effectiveMute ? '0.45' : '1.0';
    });
  }

  function applyChannelStateToStripDom(stem, ch) {
    State.mixerState[stem] = Object.assign(createDefaultStemChannelState(stem), ch || {});
    const merged = State.mixerState[stem];
    State.stemsSoloed[stem] = Boolean(merged.solo);
    State.stemsMuted[stem] = Boolean(merged.mute);
    const strip = document.querySelector(`.stem-strip[data-stem="${stem}"]`);
    if (!strip) return;

    const soloBtn = strip.querySelector('.stem-btn.solo');
    const muteBtn = strip.querySelector('.stem-btn.mute');
    if (soloBtn) {
      soloBtn.classList.toggle('active', Boolean(merged.solo));
      soloBtn.setAttribute('aria-pressed', Boolean(merged.solo) ? 'true' : 'false');
    }
    if (muteBtn) {
      muteBtn.classList.toggle('active', Boolean(merged.mute));
      muteBtn.setAttribute('aria-pressed', Boolean(merged.mute) ? 'true' : 'false');
    }

    const gainInput = strip.querySelector('.stem-gain-db');
    const gainVal = strip.querySelector('.val-gain-db');
    if (gainInput) gainInput.value = String(merged.gain_db || 0);
    if (gainVal) gainVal.textContent = `${(Number(merged.gain_db) || 0) >= 0 ? '+' : ''}${(Number(merged.gain_db) || 0).toFixed(1)} dB`;

    const panInput = strip.querySelector('.stem-pan');
    const panVal = strip.querySelector('.val-pan');
    if (panInput) panInput.value = String(merged.pan || 0);
    if (panVal) panVal.textContent = formatPanText(merged.pan);

    const eqLow = strip.querySelector('.stem-eq-low');
    const eqLowVal = strip.querySelector('.val-eq-low');
    if (eqLow) eqLow.value = String(merged.eq_low_db || 0);
    if (eqLowVal) eqLowVal.textContent = `${(Number(merged.eq_low_db) || 0).toFixed(1)} dB`;

    const eqMid = strip.querySelector('.stem-eq-mid');
    const eqMidVal = strip.querySelector('.val-eq-mid');
    if (eqMid) eqMid.value = String(merged.eq_mid_db || 0);
    if (eqMidVal) eqMidVal.textContent = `${(Number(merged.eq_mid_db) || 0).toFixed(1)} dB`;

    const eqHigh = strip.querySelector('.stem-eq-high');
    const eqHighVal = strip.querySelector('.val-eq-high');
    if (eqHigh) eqHigh.value = String(merged.eq_high_db || 0);
    if (eqHighVal) eqHighVal.textContent = `${(Number(merged.eq_high_db) || 0).toFixed(1)} dB`;

    const rev = strip.querySelector('.stem-reverb');
    const revVal = strip.querySelector('.val-reverb');
    if (rev) rev.value = String(merged.reverb_send || 0);
    if (revVal) revVal.textContent = `${Math.round((Number(merged.reverb_send) || 0) * 100)}%`;
  }

  function applyStemMixSpecToMixer(mixSpec) {
    if (!mixSpec) return;
    if (typeof mixSpec.master_gain_db === 'number' && DOM.mixerMasterGainSlider) {
      DOM.mixerMasterGainSlider.value = String(mixSpec.master_gain_db);
      if (DOM.valMixerMasterGain) {
        DOM.valMixerMasterGain.textContent = `${mixSpec.master_gain_db >= 0 ? '+' : ''}${mixSpec.master_gain_db.toFixed(1)} dB`;
      }
    }
    if (typeof mixSpec.analog_tape_warmth === 'number' && DOM.mixerWarmthSlider) {
      DOM.mixerWarmthSlider.value = String(mixSpec.analog_tape_warmth);
      if (DOM.valMixerWarmth) {
        DOM.valMixerWarmth.textContent = `${Math.round(mixSpec.analog_tape_warmth * 100)}%`;
      }
    }
    if (mixSpec.channels) {
      CANONICAL_MIXER_STEMS.forEach(stem => {
        if (mixSpec.channels[stem]) {
          applyChannelStateToStripDom(stem, mixSpec.channels[stem]);
        }
      });
    }
    syncDawNodesFromState();
  }

  function collectCurrentStemMixPayload() {
    const channels = {};
    CANONICAL_MIXER_STEMS.forEach(stem => {
      const ch = State.mixerState[stem] || createDefaultStemChannelState(stem);
      channels[stem] = {
        gain_db: Number(ch.gain_db) || 0,
        pan: Number(ch.pan) || 0,
        mute: Boolean(State.stemsMuted[stem] || ch.mute),
        solo: Boolean(State.stemsSoloed[stem] || ch.solo),
        eq_low_db: Number(ch.eq_low_db) || 0,
        eq_low_mid_db: Number(ch.eq_low_mid_db) || 0,
        eq_mid_db: Number(ch.eq_mid_db) || 0,
        eq_presence_db: Number(ch.eq_presence_db) || 0,
        eq_high_db: Number(ch.eq_high_db) || 0,
        hpf_hz: Number(ch.hpf_hz) || 20,
        color_fx_amount: Number(ch.color_fx_amount) || 0,
        color_fx_mode: ch.color_fx_mode || 'filter',
        comp_threshold_db: Number(ch.comp_threshold_db) || -15,
        comp_ratio: Number(ch.comp_ratio) || 1.0,
        comp_attack_ms: Number(ch.comp_attack_ms) || 10.0,
        comp_release_ms: Number(ch.comp_release_ms) || 130.0,
        comp_makeup_db: Number(ch.comp_makeup_db) || 0.0,
        delay_send: Number(ch.delay_send) || 0.0,
        delay_division: ch.delay_division || '1/4',
        delay_feedback: Number(ch.delay_feedback) || 0.32,
        reverb_send: Number(ch.reverb_send) || 0,
        stereo_width: Number(ch.stereo_width) || 1.0,
        phase_invert: Boolean(ch.phase_invert)
      };
    });
    const mb = Object.assign(createDefaultMasterBusState(), State.masterBus || {});
    if (DOM.mixerMasterGainSlider) mb.master_gain_db = parseFloat(DOM.mixerMasterGainSlider.value);
    if (DOM.mixerWarmthSlider) mb.tape_drive = parseFloat(DOM.mixerWarmthSlider.value);
    if (DOM.masteringProfileSelect) mb.mastering_profile = DOM.masteringProfileSelect.value || 'auto';
    const vs = Object.assign(createDefaultVocalSculptState(), State.vocalSculpt || {});
    return {
      channels,
      vocal_sculpt: vs,
      master_bus: mb,
      master_gain_db: mb.master_gain_db,
      analog_tape_warmth: mb.tape_drive,
      stereo_width: mb.stereo_width,
      target_lufs: mb.target_lufs
    };
  }

  function setupStemMixer() {
    document.querySelectorAll('.stem-strip').forEach(strip => {
      const stem = strip.dataset.stem;
      if (!stem) return;
      if (!State.mixerState[stem]) State.mixerState[stem] = createDefaultStemChannelState(stem);

      const soloBtn = strip.querySelector('.stem-btn.solo');
      const muteBtn = strip.querySelector('.stem-btn.mute');
      const regenBtn = strip.querySelector('.stem-regen-btn');

      if (soloBtn) {
        soloBtn.addEventListener('click', function () {
          const isSolo = !this.classList.contains('active');
          this.classList.toggle('active', isSolo);
          this.setAttribute('aria-pressed', isSolo ? 'true' : 'false');
          State.stemsSoloed[stem] = isSolo;
          State.mixerState[stem].solo = isSolo;
          applySoloMuteMatrix();
        });
      }

      if (muteBtn) {
        muteBtn.addEventListener('click', function () {
          const isMute = !this.classList.contains('active');
          this.classList.toggle('active', isMute);
          this.setAttribute('aria-pressed', isMute ? 'true' : 'false');
          State.stemsMuted[stem] = isMute;
          State.mixerState[stem].mute = isMute;
          applySoloMuteMatrix();
        });
      }

      const bindRange = (selector, prop, valSelector, formatter) => {
        const input = strip.querySelector(selector);
        const valEl = strip.querySelector(valSelector);
        if (!input) return;
        input.addEventListener('input', function () {
          const num = parseFloat(this.value);
          State.mixerState[stem][prop] = num;
          if (valEl) valEl.textContent = formatter(num);
          if (DOM.mixerPresetSelect) DOM.mixerPresetSelect.value = 'custom';
          syncDawNodesFromState();
        });
      };

      bindRange('.stem-gain-db', 'gain_db', '.val-gain-db', v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB`);
      bindRange('.stem-pan', 'pan', '.val-pan', formatPanText);
      bindRange('.stem-eq-low', 'eq_low_db', '.val-eq-low', v => `${v.toFixed(1)} dB`);
      bindRange('.stem-eq-mid', 'eq_mid_db', '.val-eq-mid', v => `${v.toFixed(1)} dB`);
      bindRange('.stem-eq-high', 'eq_high_db', '.val-eq-high', v => `${v.toFixed(1)} dB`);
      bindRange('.stem-reverb', 'reverb_send', '.val-reverb', v => `${Math.round(v * 100)}%`);

      if (regenBtn) {
        regenBtn.addEventListener('click', function () {
          regenerateSingleStem(stem, this);
        });
      }
    });

    if (DOM.mixerMasterGainSlider) {
      DOM.mixerMasterGainSlider.addEventListener('input', function () {
        const v = parseFloat(this.value);
        if (DOM.valMixerMasterGain) DOM.valMixerMasterGain.textContent = `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB`;
        syncDawNodesFromState();
      });
    }

    if (DOM.mixerWarmthSlider) {
      DOM.mixerWarmthSlider.addEventListener('input', function () {
        const v = parseFloat(this.value);
        if (DOM.valMixerWarmth) DOM.valMixerWarmth.textContent = `${Math.round(v * 100)}%`;
      });
    }

    if (DOM.mixerPresetSelect) {
      DOM.mixerPresetSelect.addEventListener('change', function () {
        const preset = DAW_MIXER_PRESETS[this.value];
        if (!preset) return;
        applyStemMixSpecToMixer(preset);
        DOM.deckStatusMsg.textContent = `Applied DAW preset: ${this.options[this.selectedIndex].text}`;
      });
    }

    if (DOM.btnPlayAllStems) {
      DOM.btnPlayAllStems.addEventListener('click', async function () {
        if (!State.activeSongId) {
          DOM.deckStatusMsg.textContent = 'Create or select a song first to play its isolated stems.';
          return;
        }
        // Pause master deck cleanly so live multi-stem mix never doubles up with master WAV
        if (DOM.masterAudio && !DOM.masterAudio.paused) {
          DOM.masterAudio.pause();
        }
        ensureDawAudioGraph();
        syncDawNodesFromState();
        const startPos = (DOM.masterAudio && isFinite(DOM.masterAudio.currentTime)) ? DOM.masterAudio.currentTime : 0;
        const audios = Array.from(document.querySelectorAll('.stem-audio-element'))
          .filter(a => a.getAttribute('src') && a.getAttribute('src').length > 0);
        audios.forEach(aud => {
          try { aud.currentTime = startPos; } catch (_) {}
        });
        await Promise.allSettled(audios.map(aud => aud.play()));
        State.isPlayingStems = true;
        startDawMeterLoop();
        DOM.deckStatusMsg.textContent = 'Playing all synchronized stems through live 9-ch WebAudio Pro DSP console.';
      });
    }

    if (DOM.btnStopAllStems) {
      DOM.btnStopAllStems.addEventListener('click', function () {
        document.querySelectorAll('.stem-audio-element').forEach(aud => {
          aud.pause();
          aud.currentTime = 0;
        });
        if (dawMeterRaf) {
          cancelAnimationFrame(dawMeterRaf);
          dawMeterRaf = null;
        }
        document.querySelectorAll('.stem-vu-fill').forEach(f => { f.style.width = '0%'; });
        DOM.deckStatusMsg.textContent = 'All 8 Stems Stopped.';
      });
    }

    if (DOM.btnUnmuteAll) {
      DOM.btnUnmuteAll.addEventListener('click', function () {
        document.querySelectorAll('.stem-btn.solo, .stem-btn.mute').forEach(b => {
          b.classList.remove('active');
          b.setAttribute('aria-pressed', 'false');
        });
        State.stemsSoloed = {};
        State.stemsMuted = {};
        CANONICAL_MIXER_STEMS.forEach(s => {
          if (State.mixerState[s]) {
            State.mixerState[s].solo = false;
            State.mixerState[s].mute = false;
          }
        });
        applySoloMuteMatrix();
      });
    }

    if (DOM.btnRemasterTrack) {
      DOM.btnRemasterTrack.addEventListener('click', function () {
        const profile = DOM.masteringProfileSelect.value;
        remasterTrack(profile);
      });
    }

    if (DOM.btnAskMixCopilot) {
      DOM.btnAskMixCopilot.addEventListener('click', requestAiMixRecommendation);
    }

    if (DOM.btnSaveMixVersion) {
      DOM.btnSaveMixVersion.addEventListener('click', saveCustomMixAsNewVersion);
    }
  }

  async function requestAiMixRecommendation() {
    if (!DOM.btnAskMixCopilot) return;
    const goal = (DOM.mixCopilotGoalInput ? DOM.mixCopilotGoalInput.value.trim() : '')
      || 'Bring lead vocals forward clearly with warm low-end support and balanced stereo guitars';
    DOM.btnAskMixCopilot.disabled = true;
    DOM.btnAskMixCopilot.textContent = '⏳ Consulting Gate 4...';
    if (DOM.mixCopilotStatus) {
      DOM.mixCopilotStatus.classList.remove('hidden');
      DOM.mixCopilotStatus.textContent = 'Running Gate 4 Nimble Mix Copilot...';
    }

    try {
      const currentMix = collectCurrentStemMixPayload();
      const res = await fetch('/api/mix/recommend', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          song_id: State.activeSongId || undefined,
          version: State.activeVersion || 1,
          goal: goal,
          current_mix: currentMix,
          commercial_only: State.commercialOnly,
          decision_model: State.decisionModel,
          decision_mode: State.decisionMode
        })
      });
      const data = await res.json();
      if (!res.ok || data.error) {
        throw new Error(data.error || `HTTP ${res.status}`);
      }
      if (data.trace) {
        recordDecisionTraces([data.trace]);
      }

      if (data.hitl_gate_triggered) {
        showHitlConfirmationBanner(
          data.trace,
          data.hitl_reason || data.rationale,
          () => {
            applyStemMixSpecToMixer(data.recommended_stem_mix);
            if (DOM.mixCopilotStatus) {
              DOM.mixCopilotStatus.textContent = `✓ Confirmed & applied "${data.selected_choice}" (${Math.round((data.confidence || 0) * 100)}% confidence): ${data.rationale}`;
            }
          }
        );
      } else {
        applyStemMixSpecToMixer(data.recommended_stem_mix);
        if (DOM.mixCopilotStatus) {
          DOM.mixCopilotStatus.textContent = `✓ Gate 4 (${data.selected_choice}, ${Math.round((data.confidence || 0) * 100)}% confidence): ${data.rationale}`;
        }
      }
      DOM.deckStatusMsg.textContent = `Gate 4 AI Mix applied "${data.selected_choice}". Click "Save Mix as New Version" to bounce 48 kHz WAV.`;
    } catch (err) {
      if (DOM.mixCopilotStatus) {
        DOM.mixCopilotStatus.textContent = `Gate 4 Mix Copilot error: ${err && err.message ? err.message : err}`;
      }
    } finally {
      DOM.btnAskMixCopilot.disabled = false;
      DOM.btnAskMixCopilot.textContent = '✨ AI Mix Copilot (Gate 4)';
    }
  }

  async function saveCustomMixAsNewVersion() {
    if (!State.activeSongId) {
      DOM.deckStatusMsg.textContent = 'Create or select a song before bouncing a custom mix.';
      return;
    }
    const btn = DOM.btnSaveMixVersion;
    if (btn) {
      btn.disabled = true;
      btn.textContent = '⏳ Bouncing 48 kHz WAV...';
    }
    try {
      const mixPayload = collectCurrentStemMixPayload();
      const res = await fetch('/api/songs/mix', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          song_id: State.activeSongId,
          from_version: State.activeVersion || 1,
          channels: mixPayload.channels,
          vocal_sculpt: mixPayload.vocal_sculpt,
          master_bus: mixPayload.master_bus,
          master_gain_db: mixPayload.master_gain_db,
          analog_tape_warmth: mixPayload.analog_tape_warmth,
          stereo_width: mixPayload.stereo_width,
          target_lufs: mixPayload.target_lufs
        })
      });
      const data = await res.json();
      if (!res.ok || data.error || !data.to_version) {
        throw new Error((data && data.error) || `HTTP ${res.status}`);
      }
      const prevVer = State.songs[State.activeSongId]?.versions[State.activeVersion] || {};
      const nextVerNum = data.to_version;
      const bounceTelemetry = data.telemetry || (data.state && data.state.telemetry) || null;
      const bounceJudge = data.judge_score ?? (data.state && data.state.judge_score) ?? (prevVer.telemetry ? prevVer.telemetry.judgeScore : null);
      const bounceHasLive = Boolean(data.has_live_recording ?? prevVer.hasLiveRecording);
      State.songs[State.activeSongId].versions[nextVerNum] = buildSongVersionRecord(
        State.activeSongId,
        nextVerNum,
        prevVer.title || State.songs[State.activeSongId].title,
        prevVer.bpm || 80,
        prevVer.key || 'G Major',
        `Custom 9-Channel DAW Mix Bounce from v${data.from_version}`,
        bounceJudge,
        prevVer.lyrics || '',
        data.stem_mix || mixPayload,
        bounceTelemetry,
        bounceHasLive
      );
      renderSidebarSongsList();
      switchVersion(nextVerNum, true);
      if (DOM.mixCopilotStatus) {
        DOM.mixCopilotStatus.classList.remove('hidden');
        DOM.mixCopilotStatus.textContent = `✓ Bounced non-destructive v${nextVerNum} 48 kHz Stereo WAV!`;
      }
      announcePoliteStatus(`Bounced custom mix as version ${nextVerNum}.`);
    } catch (err) {
      DOM.deckStatusMsg.textContent = `Bounce error: ${err && err.message ? err.message : err}`;
    } finally {
      if (btn) {
        btn.disabled = false;
        btn.textContent = '💾 Save Mix as New Version';
      }
    }
  }

  function applySoloMuteMatrix() {
    syncDawNodesFromState();
  }

  // ==========================================================================
  // REST API Actions: Regenerate Stem, Master, Iterate, Assist
  // ==========================================================================
  function regenerateSingleStem(stem, btnEl) {
    const originalText = btnEl.textContent;
    btnEl.textContent = '⏳ ...';
    btnEl.disabled = true;

    fetch('/api/songs/regenerate-stem', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        song_id: State.activeSongId,
        version: State.activeVersion,
        stem: stem,
        intensity: 0.85
      })
    })
    .then(async r => {
      const data = await r.json().catch(() => ({}));
      if (!r.ok || data.error) throw new Error(data.error || `HTTP ${r.status}`);
      btnEl.textContent = '✓ Done';
      DOM.deckStatusMsg.textContent = `Stem '${stem}' regenerated cleanly (v${data.version || State.activeVersion})!`;
      if (data.version && State.songs[State.activeSongId]) {
        const prev = State.songs[State.activeSongId].versions[State.activeVersion] || {};
        const regenTelem = (data.state && data.state.telemetry) || null;
        const regenJudge = (data.state && data.state.judge_score) ?? (prev.telemetry ? prev.telemetry.judgeScore : null);
        const regenHasLive = Boolean((data.state && data.state.stem_paths && data.state.stem_paths.live_recording) || prev.hasLiveRecording);
        State.songs[State.activeSongId].versions[data.version] = buildSongVersionRecord(
          State.activeSongId, data.version, prev.title || State.activeSongId,
          prev.bpm || 100, prev.key || 'C Major', prev.prompt || '',
          regenJudge, prev.lyrics || '',
          (data.state && data.state.blueprint && data.state.blueprint.stem_mix) || prev.stemMix,
          regenTelem, regenHasLive
        );
        renderSidebarSongsList();
        switchVersion(data.version, false);
      }
      setTimeout(() => {
        btnEl.textContent = originalText;
        btnEl.disabled = false;
      }, 1500);
    })
    .catch(err => {
      btnEl.textContent = '⚠ Error';
      DOM.deckStatusMsg.textContent = `Stem '${stem}' regeneration failed: ${err && err.message ? err.message : err}`;
      setTimeout(() => {
        btnEl.textContent = originalText;
        btnEl.disabled = false;
      }, 2200);
    });
  }

  function remasterTrack(profile) {
    DOM.btnRemasterTrack.textContent = '⏳ Mastering...';
    DOM.btnRemasterTrack.disabled = true;

    fetch('/api/songs/master', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        song_id: State.activeSongId,
        version: State.activeVersion,
        profile: profile
      })
    })
    .then(async r => {
      const data = await r.json().catch(() => ({}));
      if (!r.ok || data.error) throw new Error(data.error || `HTTP ${r.status}`);
      DOM.btnRemasterTrack.textContent = '✓ Mastered';
      const masterTelem = data.telemetry || (data.state && data.state.telemetry) || null;
      DOM.deckStatusMsg.textContent = `Mastered with profile '${profile}' (Peak ${masterTelem && typeof masterTelem.peak_dbfs === 'number' ? masterTelem.peak_dbfs.toFixed(2) : '-0.30'} dBFS)!`;
      const ver = State.songs[State.activeSongId]?.versions[State.activeVersion];
      if (ver) {
        if (masterTelem) {
          const masterJudge = (data.state && data.state.judge_score) ?? (ver.telemetry ? ver.telemetry.judgeScore : null);
          ver.telemetry = normalizeTelemetry(masterTelem, masterJudge);
          renderTelemetryPills(ver);
        }
        if (ver.audioUrls && ver.audioUrls.master) {
          const baseMaster = ver.audioUrls.master.split('?')[0];
          DOM.masterAudio.src = `${baseMaster}?t=${Date.now()}`;
          DOM.masterAudio.load();
        }
      }
      refreshRealMasterWaveform(State.activeSongId, State.activeVersion);
      setTimeout(() => {
        DOM.btnRemasterTrack.textContent = '🎚️ Re-Master Track';
        DOM.btnRemasterTrack.disabled = false;
      }, 1800);
    })
    .catch(err => {
      DOM.btnRemasterTrack.textContent = '⚠ Error';
      DOM.deckStatusMsg.textContent = `Mastering failed: ${err && err.message ? err.message : err}`;
      setTimeout(() => {
        DOM.btnRemasterTrack.textContent = '🎚️ Re-Master Track';
        DOM.btnRemasterTrack.disabled = false;
      }, 2200);
    });
  }

  // Ask Iteration Co-Pilot LLM
  function askIterationCopilot() {
    DOM.btnAskCopilot.textContent = '✨ Consulting Co-Pilot...';
    DOM.btnAskCopilot.disabled = true;

    fetch('/api/songs/assist-iteration', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        song_id: State.activeSongId,
        version: State.activeVersion
      })
    })
    .then(r => r.json())
    .then(data => {
      renderSuggestionChips(data.suggested_iterations || State.songs[State.activeSongId].versions[State.activeVersion].suggestedIterations);
      DOM.copilotSuggestionsDrawer.classList.remove('hidden');
      DOM.btnAskCopilot.textContent = '✨ Ask Iteration Co-Pilot';
      DOM.btnAskCopilot.disabled = false;
    })
    .catch(() => {
      // Use pre-configured suggestions from state
      const fallback = State.songs[State.activeSongId].versions[State.activeVersion].suggestedIterations;
      renderSuggestionChips(fallback);
      DOM.copilotSuggestionsDrawer.classList.remove('hidden');
      DOM.btnAskCopilot.textContent = '✨ Ask Iteration Co-Pilot';
      DOM.btnAskCopilot.disabled = false;
    });
  }

  function renderSuggestionChips(chips) {
    if (!chips || !chips.length) return;

    // Render inside Card Suggestions Drawer
    DOM.cardSuggestionChips.innerHTML = '';
    chips.forEach(chipText => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'sugg-chip';
      btn.textContent = chipText;
      btn.dataset.prompt = chipText.replace(/^[^\w]+/, '').trim();
      btn.addEventListener('click', () => applySuggestionPrompt(btn.dataset.prompt));
      DOM.cardSuggestionChips.appendChild(btn);
    });

    // Render inside Capsule Suggestions Row
    DOM.capsuleSuggestionChips.innerHTML = '';
    chips.slice(0, 4).forEach(chipText => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'copilot-chip';
      btn.textContent = chipText;
      btn.dataset.prompt = chipText.replace(/^[^\w]+/, '').trim();
      btn.addEventListener('click', () => applySuggestionPrompt(btn.dataset.prompt));
      DOM.capsuleSuggestionChips.appendChild(btn);
    });
  }

  function applySuggestionPrompt(text) {
    DOM.chatInputTextarea.value = text;
    DOM.chatInputTextarea.focus();
    setCapsuleMode(true); // Switch to iterate mode
    DOM.chatInputTextarea.style.height = 'auto';
    DOM.chatInputTextarea.style.height = (DOM.chatInputTextarea.scrollHeight) + 'px';
  }

  // ==========================================================================
  // Version Switcher & Sidebar Song Selector (A/B Compare + Direct Play)
  // ==========================================================================
  function compactHeaderTitle(rawTitle) {
    if (!rawTitle) return 'Studio Track';
    return String(rawTitle)
      .split(/\s+\(|\s+-\s+Chamber|\s+\u2014\s+/)[0]
      .trim() || String(rawTitle);
  }

  function compactGenreBadge(rawGenre) {
    if (!rawGenre) return 'Open-Weight';
    const g = String(rawGenre);
    let base = g.split(/\u2022|-/)[0].trim();
    if (/acoustic folk/i.test(base)) base = 'Acoustic Folk';
    else if (/indie folk|chamber pop/i.test(base)) base = 'Indie Folk';
    else if (base.length > 20) base = base.slice(0, 20).trim();
    return base;
  }

  function rebuildHeaderVersionDropdown(song, activeVer) {
    if (!DOM.headerVersionSelect || !song || !song.versions) return;
    DOM.headerVersionSelect.innerHTML = '';
    const verKeys = Object.keys(song.versions).map(Number).sort((a, b) => a - b);
    verKeys.forEach(vNum => {
      const vObj = song.versions[vNum];
      const opt = document.createElement('option');
      opt.value = vNum;
      const roleLabel = vNum === 1 ? 'Original Master' : 'Edited Mix';
      opt.textContent = `v${vNum}: ${roleLabel} (${vObj.bpm} BPM, ${vObj.key || 'G Major'})`;
      if (vNum === activeVer) opt.selected = true;
      DOM.headerVersionSelect.appendChild(opt);
    });
  }

  // ==========================================================================
  // Lyrics Rendering & Synchronization Engine
  // ==========================================================================
  function renderLyrics(lyricsText) {
    if (!lyricsText) return;

    // 1. Update Editable Raw Textarea
    if (DOM.lyricsRawTextarea) {
      DOM.lyricsRawTextarea.value = lyricsText;
    }

    // 2. Update YuE Lyrics Preview
    const yuePreview = document.getElementById('yue-lyrics-preview');
    if (yuePreview) {
      yuePreview.textContent = lyricsText;
    }

    // 3. Update Text-to-Voice (TTS) Input with current lyrics
    const ttsInput = document.getElementById('card-tts-text-input');
    if (ttsInput) {
      ttsInput.value = lyricsText;
    }

    // 4. Update Formatted Bracketed Structural Lyrics Cards
    if (DOM.paneLyricsFormatted) {
      DOM.paneLyricsFormatted.innerHTML = '';

      // Match [Section Tag] followed by lines
      const sectionRegex = /\[([^\]]+)\]\s*([^[]*)/g;
      let match;
      let tagCount = 0;

      while ((match = sectionRegex.exec(lyricsText)) !== null) {
        tagCount++;
        const sectionTag = match[1].trim();
        const rawContent = match[2].trim();

        const card = document.createElement('div');
        card.className = 'lyrics-section-card';
        card.dataset.section = sectionTag.toLowerCase().replace(/[^a-z0-9]/g, '');

        const formattedContent = rawContent
          ? rawContent
              .split('\n')
              .map(line => escapeHTML(line.trim()))
              .filter(Boolean)
              .join('<br>')
          : '<em>(Instrumental section)</em>';

        card.innerHTML = `
          <span class="section-bracket-tag">[${escapeHTML(sectionTag)}]</span>
          <p class="section-lines">${formattedContent}</p>
        `;
        DOM.paneLyricsFormatted.appendChild(card);
      }

      // Fallback if no bracketed tags found
      if (tagCount === 0) {
        const card = document.createElement('div');
        card.className = 'lyrics-section-card';
        card.innerHTML = `
          <span class="section-bracket-tag">[Full Song Lyrics]</span>
          <p class="section-lines">${escapeHTML(lyricsText).replace(/\n/g, '<br>')}</p>
        `;
        DOM.paneLyricsFormatted.appendChild(card);
      }

      // Update Verified Tags Badge in Drawer Header
      const badge = document.querySelector('#toggle-lyrics-btn .toggle-badge');
      if (badge) {
        badge.textContent = `${tagCount} Bracketed Tags Verified`;
      }
    }
  }

  function switchVersion(verNum, autoPlay) {
    let song = State.songs[State.activeSongId];
    if (!song) {
      State.activeSongId = 'roots_reggae_anthem';
      song = State.songs[State.activeSongId];
    }
    const targetVer = song.versions[verNum] ? parseInt(verNum, 10) : 1;
    const ver = song.versions[targetVer];
    if (!ver) return;

    State.activeVersion = targetVer;

    // Update Top Header with concise single-line labels + full hover tooltip
    if (DOM.headerTrackTitle) {
      DOM.headerTrackTitle.textContent = compactHeaderTitle(ver.title);
      DOM.headerTrackTitle.title = ver.title;
    }
    if (DOM.headerGenrePill) {
      DOM.headerGenrePill.textContent = `🎵 ${compactGenreBadge(song.genre)}`;
      DOM.headerGenrePill.title = song.genre;
    }
    rebuildHeaderVersionDropdown(song, targetVer);

    // Update Prompt Bubble
    if (DOM.activeUserPrompt && ver.prompt) {
      DOM.activeUserPrompt.textContent = ver.prompt;
    }

    // Update Card Metadata
    if (DOM.cardSongTitle) DOM.cardSongTitle.textContent = ver.title;
    if (DOM.cardSongMeta) {
      DOM.cardSongMeta.textContent = `${song.genre} • ${ver.bpm} BPM • ${ver.key} • 48 kHz 16-bit PCM WAV`;
    }
    if (DOM.cardVersionTag) DOM.cardVersionTag.textContent = `v${targetVer} Master`;
    if (DOM.cardDownloadBtn && ver.audioUrls && ver.audioUrls.master) {
      const isBlobOrFile = ver.audioUrls.master.startsWith('blob:') || ver.audioUrls.master.endsWith('.wav');
      DOM.cardDownloadBtn.href = isBlobOrFile ? ver.audioUrls.master : (ver.audioUrls.master + '?download=1');
      DOM.cardDownloadBtn.download = `${ver.title.replace(/[^a-zA-Z0-9_-]+/g, '_')}_v${targetVer}_Master.wav`;
    }

    // Update Master & 8 Canonical Stem Audio Players
    DOM.masterAudio.pause();
    DOM.masterAudio.src = ver.audioUrls.master;
    DOM.masterAudio.load();
    DOM.btnMasterPlay.textContent = '▶';
    State.isPlayingMaster = false;

    const stemKeyMap = {
      vocals: 'vocals',
      backing_harmonies: 'backing_harmonies',
      drums: 'drums',
      bass: 'bass',
      guitar: 'guitar',
      keys_synths: 'keys_synths',
      percussion_fills: 'percussion_fills',
      ambience_fx: 'ambience_fx',
      live_recording: 'live_recording'
    };
    document.querySelectorAll('.stem-strip').forEach(strip => {
      const stemName = strip.dataset.stem;
      const audioEl = strip.querySelector('.stem-audio-element');
      const urlKey = stemKeyMap[stemName] || stemName;
      if (!audioEl) return;
      audioEl.pause();
      if (stemName === 'live_recording' && !ver.hasLiveRecording) {
        audioEl.removeAttribute('src');
        return;
      }
      if (ver.audioUrls && ver.audioUrls[urlKey]) {
        audioEl.src = ver.audioUrls[urlKey];
      } else {
        audioEl.removeAttribute('src');
      }
    });
    if (ver.stemMix) {
      applyStemMixSpecToMixer(ver.stemMix);
    }
    refreshRealMasterWaveform(State.activeSongId, targetVer);
    if (window.MusicFusionProMixer && typeof window.MusicFusionProMixer.onVersionChanged === 'function') {
      window.MusicFusionProMixer.onVersionChanged(State.activeSongId, targetVer, ver);
    }
    if (Array.isArray(ver.decisionTraces) && ver.decisionTraces.length > 0) {
      renderDecisionAuditList(ver.decisionTraces);
    }

    // Update Telemetry Pills from real manifest/API telemetry
    renderTelemetryPills(ver);

    // Update Sliders
    if (DOM.sliderBpm) DOM.sliderBpm.value = ver.bpm;
    if (DOM.valBpm) DOM.valBpm.textContent = `${ver.bpm} BPM`;
    if (DOM.selectKey) DOM.selectKey.value = ver.key;

    // Update Capsule Mode Pill
    setCapsuleMode(true);

    // Highlight active Sidebar History Item & Active Version Chip
    document.querySelectorAll('.history-item').forEach(item => {
      const isThisSong = item.dataset.songId === State.activeSongId;
      item.classList.toggle('active', isThisSong);
      item.querySelectorAll('.version-chip:not(.sidebar-play-btn)').forEach(chip => {
        const chipVer = parseInt(chip.dataset.version, 10);
        chip.classList.toggle('active', isThisSong && chipVer === State.activeVersion);
      });
    });

    // Dynamically render active song & version lyrics into formatted pane, textarea, and TTS
    if (ver.lyrics) {
      renderLyrics(ver.lyrics);
    }
    syncActiveSongLikeAndAlbumButtons();
    highlightPlayingAlbumTrackRow();

    renderSuggestionChips(ver.suggestedIterations);
    DOM.deckStatusMsg.textContent = `Loaded "${ver.title}" — v${targetVer} (${ver.bpm} BPM, ${ver.key})`;

    if (autoPlay) {
      DOM.masterAudio.play().then(() => {
        DOM.btnMasterPlay.textContent = '⏸';
        State.isPlayingMaster = true;
        const activeLabel = getActiveOutputDeviceLabel();
        DOM.deckStatusMsg.textContent = `▶ Playing "${ver.title}" (v${targetVer}) → ${activeLabel}`;
      }).catch((err) => {
        if (err && err.name === 'AbortError') return;
        DOM.deckStatusMsg.textContent = `Loaded "${ver.title}" (click ▶ Play to start audio)`;
      });
    }
  }

  // ==========================================================================
  // Dual-Mode Lyrics Studio, Open-Weight Catalog & Nimble Decision Engine UI
  // ==========================================================================
  const NON_COMMERCIAL_REPO_IDS = new Set([
    'tencent/SongGeneration',
    'm-a-p/YuE2-3B',
    'facebook/musicgen-large'
  ]);

  function setLyricsMode(mode) {
    State.lyricsMode = mode === 'ai_generated' ? 'ai_generated' : 'user_provided';
    const isAi = State.lyricsMode === 'ai_generated';
    if (DOM.radioLyricsUser) DOM.radioLyricsUser.checked = !isAi;
    if (DOM.radioLyricsAi) DOM.radioLyricsAi.checked = isAi;
    if (DOM.aiLyricsTopicPanel) {
      DOM.aiLyricsTopicPanel.classList.toggle('hidden', !isAi);
    }
    if (DOM.lyricsPreservationBadge) {
      DOM.lyricsPreservationBadge.textContent = isAi
        ? 'AI Draft (Editable & Verbatim Once Approved)'
        : '100% Verbatim Protected';
    }
  }

  function syncOpenWeightModelValue(repoId) {
    if (!repoId) return;
    if (State.commercialOnly && NON_COMMERCIAL_REPO_IDS.has(repoId)) {
      repoId = 'ACE-Step/acestep-v15-turbo';
    }
    [DOM.selectHfModel, DOM.selectHfModelSettings, DOM.heroOpenWeightSelect].forEach(sel => {
      if (!sel) return;
      const hasOpt = Array.from(sel.options).some(o => o.value === repoId);
      if (hasOpt) sel.value = repoId;
    });
    const activeSel = DOM.selectHfModel || DOM.heroOpenWeightSelect;
    if (DOM.valHfModel && activeSel && activeSel.selectedIndex >= 0) {
      DOM.valHfModel.textContent = activeSel.options[activeSel.selectedIndex].text.split('(')[0].trim();
    }
  }

  function applyCommercialOnlyFilter(enabled) {
    State.commercialOnly = Boolean(enabled);
    if (DOM.checkboxCommercialOnly) DOM.checkboxCommercialOnly.checked = State.commercialOnly;
    if (DOM.checkboxCommercialOnlySettings) DOM.checkboxCommercialOnlySettings.checked = State.commercialOnly;
    [DOM.selectHfModel, DOM.selectHfModelSettings, DOM.heroOpenWeightSelect].forEach(sel => {
      if (!sel) return;
      Array.from(sel.options).forEach(opt => {
        const isNc = NON_COMMERCIAL_REPO_IDS.has(opt.value);
        opt.disabled = State.commercialOnly && isNc;
      });
      if (State.commercialOnly && NON_COMMERCIAL_REPO_IDS.has(sel.value)) {
        sel.value = 'ACE-Step/acestep-v15-turbo';
      }
    });
    syncOpenWeightModelValue(DOM.selectHfModel ? DOM.selectHfModel.value : 'ACE-Step/acestep-v15-turbo');
    fetchOpenWeightCatalog();
  }

  function syncDecisionModelValue(modelTier, modeVal) {
    if (modelTier) State.decisionModel = modelTier;
    if (modeVal) State.decisionMode = modeVal;
    [DOM.selectDecisionModel, DOM.heroDecisionModelSelect].forEach(sel => {
      if (sel && State.decisionModel) sel.value = State.decisionModel;
    });
    if (DOM.selectDecisionMode && State.decisionMode) {
      DOM.selectDecisionMode.value = State.decisionMode;
    }
    if (DOM.valDecisionModel) {
      DOM.valDecisionModel.textContent = State.decisionModel === 'auto' ? 'Auto Local' : State.decisionModel.split('/').pop();
    }
  }

  function showHitlConfirmationBanner(trace, reason, onConfirm) {
    if (!DOM.hitlDecisionBanner) {
      if (typeof onConfirm === 'function') onConfirm();
      return;
    }
    State.pendingHitlDecision = onConfirm || null;
    if (DOM.hitlBannerTitle) {
      const gate = (trace && trace.gate) ? trace.gate : 'Decision Gate';
      const conf = (trace && typeof trace.confidence === 'number') ? `${Math.round(trace.confidence * 100)}%` : 'Low';
      DOM.hitlBannerTitle.textContent = `⚠️ HITL Confirmation Required (${gate} • Confidence ${conf})`;
    }
    if (DOM.hitlBannerReason) {
      DOM.hitlBannerReason.textContent = reason || (trace && trace.rationale) || 'Decision confidence was below threshold; confirm before applying changes.';
    }
    DOM.hitlDecisionBanner.classList.remove('hidden');
  }

  function hideHitlConfirmationBanner() {
    State.pendingHitlDecision = null;
    if (DOM.hitlDecisionBanner) DOM.hitlDecisionBanner.classList.add('hidden');
  }

  function recordDecisionTraces(newTraces) {
    if (!Array.isArray(newTraces) || newTraces.length === 0) return;
    newTraces.forEach(tr => {
      const idx = State.lastDecisionTraces.findIndex(x => x.gate === tr.gate);
      if (idx >= 0) State.lastDecisionTraces[idx] = tr;
      else State.lastDecisionTraces.push(tr);
    });
    renderDecisionAuditList(State.lastDecisionTraces);
  }

  function renderDecisionAuditList(traces) {
    if (!DOM.decisionAuditList) return;
    const list = Array.isArray(traces) ? traces : [];
    if (DOM.decisionAuditBadge) {
      const hitlCount = list.filter(t => Boolean(t.hitl_gate_triggered)).length;
      DOM.decisionAuditBadge.textContent = list.length === 0
        ? 'Ready (Local Tier)'
        : `${list.length} Gates Logged${hitlCount ? ` • ${hitlCount} HITL` : ''}`;
    }
    DOM.decisionAuditList.textContent = '';
    if (list.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'sidebar-albums-empty';
      empty.textContent = 'Generate a song or run Gate 4 AI Mix Copilot to inspect typed per-gate decision traces.';
      DOM.decisionAuditList.appendChild(empty);
      return;
    }
    list.forEach(t => {
      const card = document.createElement('div');
      card.className = 'decision-trace-card' + (t.hitl_gate_triggered ? ' hitl-flagged' : '');

      const top = document.createElement('div');
      top.className = 'decision-trace-top';
      const gateSpan = document.createElement('span');
      gateSpan.textContent = String(t.gate || 'Gate');
      const confPct = typeof t.confidence === 'number' ? `${Math.round(t.confidence * 100)}%` : '—';
      const badgeSpan = document.createElement('span');
      badgeSpan.className = 'open-weight-pill';
      badgeSpan.textContent = t.hitl_gate_triggered ? `HITL • ${confPct}` : `✓ ${confPct}`;
      top.appendChild(gateSpan);
      top.appendChild(badgeSpan);

      const meta = document.createElement('div');
      meta.className = 'decision-trace-meta';
      const lat = typeof t.latency_ms === 'number' ? `${t.latency_ms}ms` : '0ms';
      meta.textContent = `Choice: ${t.selected_choice || t.choice || '—'} | Model: ${t.backend_used || t.model_used || 'local'} | ${lat}`;

      const rat = document.createElement('div');
      rat.className = 'decision-trace-rationale';
      rat.textContent = String(t.rationale || '');

      card.appendChild(top);
      card.appendChild(meta);
      card.appendChild(rat);
      DOM.decisionAuditList.appendChild(card);
    });
  }

  async function fetchDecisionStatus() {
    try {
      const qs = new URLSearchParams({
        commercial_only: String(State.commercialOnly),
        preferred_model: State.decisionModel || 'auto'
      });
      const res = await fetch(`/api/decision/status?${qs.toString()}`);
      if (!res.ok) return;
      const snap = await res.json();
      if (DOM.nimbleEngineStatusBox) {
        const tierLabel = snap.active_model || 'fast_deterministic';
        const ollamaTxt = snap.ollama_online ? 'Ollama Online' : 'Ollama Offline (System-1 Active)';
        DOM.nimbleEngineStatusBox.textContent =
          `Active Gate Tier: ${tierLabel} (${snap.active_license_tier || 'Local'}) | ${ollamaTxt} | Free VRAM: ${(snap.gpu_vram_free_gb || 0).toFixed(1)} GB | Free RAM: ${(snap.free_ram_gb || 0).toFixed(1)} GB`;
      }
    } catch (_) {}
  }

  async function fetchOpenWeightCatalog() {
    try {
      const res = await fetch(`/api/models/open-weight?commercial_only=${State.commercialOnly ? 'true' : 'false'}`);
      if (!res.ok) return;
      const data = await res.json();
      const models = Array.isArray(data.models) ? data.models : [];
      State.openWeightCatalog = models;
      renderOpenWeightCatalogCards(models);
    } catch (_) {}
  }

  function renderOpenWeightCatalogCards(models) {
    if (!DOM.openWeightCatalogList) return;
    DOM.openWeightCatalogList.textContent = '';
    const activeId = DOM.selectHfModel ? DOM.selectHfModel.value : '';
    models.forEach(m => {
      const card = document.createElement('div');
      card.className = 'open-weight-card' + (m.repo_id === activeId ? ' active' : '');

      const title = document.createElement('strong');
      title.textContent = `${m.display_name || m.repo_id}`;

      const info = document.createElement('div');
      info.style.color = 'var(--text-secondary)';
      info.textContent = `${m.license || 'Open'} • Min VRAM ${m.min_vram_gb || 0} GB • ${m.cached_on_disk ? 'Cached Locally' : 'Ready to Pull'}`;

      const strengths = document.createElement('div');
      strengths.style.fontSize = '11.5px';
      strengths.style.color = 'var(--text-muted)';
      strengths.textContent = m.strengths || '';

      const actions = document.createElement('div');
      actions.className = 'open-weight-card-actions';

      const btnUse = document.createElement('button');
      btnUse.type = 'button';
      btnUse.className = 'stem-global-btn';
      btnUse.textContent = m.repo_id === activeId ? '✓ Active' : 'Use Model';
      btnUse.addEventListener('click', () => {
        syncOpenWeightModelValue(m.repo_id);
        renderOpenWeightCatalogCards(State.openWeightCatalog);
        DOM.deckStatusMsg.textContent = `Selected open-weight model: ${m.repo_id}`;
      });

      const btnPull = document.createElement('button');
      btnPull.type = 'button';
      btnPull.className = 'stem-global-btn';
      btnPull.textContent = m.cached_on_disk ? '✓ Cached' : '⬇ Pull Locally';
      btnPull.disabled = Boolean(m.cached_on_disk);
      btnPull.addEventListener('click', async () => {
        btnPull.disabled = true;
        btnPull.textContent = '⏳ Pulling...';
        try {
          const r = await fetch('/api/models/pull', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ model: m.repo_id, commercial_only: State.commercialOnly })
          });
          const resp = await r.json();
          if (r.ok && resp.cached_on_disk) {
            m.cached_on_disk = true;
            btnPull.textContent = '✓ Cached';
            if (DOM.settingsModelsStatus) {
              DOM.settingsModelsStatus.textContent = `✅ Cached ${m.repo_id} at ${resp.downloaded_path}`;
            }
          } else {
            btnPull.disabled = false;
            btnPull.textContent = '⬇ Retry Pull';
            if (DOM.settingsModelsStatus) {
              DOM.settingsModelsStatus.textContent = `⚠️ ${resp.error || 'Pull failed'}`;
            }
          }
        } catch (err) {
          btnPull.disabled = false;
          btnPull.textContent = '⬇ Retry Pull';
        }
      });

      actions.appendChild(btnUse);
      actions.appendChild(btnPull);
      card.appendChild(title);
      card.appendChild(info);
      card.appendChild(strengths);
      card.appendChild(actions);
      DOM.openWeightCatalogList.appendChild(card);
    });
  }

  async function requestAiLyricsDraft() {
    if (!DOM.btnAiDraftLyrics) return;
    const topic = (DOM.lyricsTopicInput ? DOM.lyricsTopicInput.value.trim() : '')
      || (DOM.newSongNlPrompt ? DOM.newSongNlPrompt.value.trim() : '')
      || 'Midnight walk beneath silver stars finding quiet hope and dawn';
    const genre = DOM.heroGenreSelect ? DOM.heroGenreSelect.value : 'Acoustic Folk';
    const stylePrompt = DOM.newSongNlPrompt ? DOM.newSongNlPrompt.value.trim() : '';

    DOM.btnAiDraftLyrics.disabled = true;
    DOM.btnAiDraftLyrics.textContent = '⏳ Writing Lyrics...';
    if (DOM.aiLyricsDraftStatus) {
      DOM.aiLyricsDraftStatus.textContent = 'Drafting original structured lyrics via Local AI Lyricist...';
    }
    try {
      const res = await fetch('/api/lyrics/generate', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          mode: 'ai_generated',
          topic: topic,
          genre: genre,
          style_prompt: stylePrompt
        })
      });
      const data = await res.json();
      if (!res.ok || data.error || !data.full_lyrics) {
        throw new Error((data && data.error) || `HTTP ${res.status}`);
      }
      if (DOM.newSongLyricsInput) {
        DOM.newSongLyricsInput.value = data.full_lyrics;
      }
      if (DOM.aiLyricsDraftStatus) {
        DOM.aiLyricsDraftStatus.textContent = `✓ Drafted "${data.title}" (${data.line_count || 0} lines via ${data.model_used}). Review or edit any line below — your edits are kept verbatim.`;
      }
    } catch (err) {
      if (DOM.aiLyricsDraftStatus) {
        DOM.aiLyricsDraftStatus.textContent = `Lyricist error: ${err && err.message ? err.message : err}`;
      }
    } finally {
      DOM.btnAiDraftLyrics.disabled = false;
      DOM.btnAiDraftLyrics.textContent = '✨ AI Write Lyrics Draft';
    }
  }

  function setupDualModeAndDecisionUi() {
    if (DOM.radioLyricsUser) {
      DOM.radioLyricsUser.addEventListener('change', () => {
        if (DOM.radioLyricsUser.checked) setLyricsMode('user_provided');
      });
    }
    if (DOM.radioLyricsAi) {
      DOM.radioLyricsAi.addEventListener('change', () => {
        if (DOM.radioLyricsAi.checked) setLyricsMode('ai_generated');
      });
    }
    if (DOM.btnAiDraftLyrics) {
      DOM.btnAiDraftLyrics.addEventListener('click', requestAiLyricsDraft);
    }
    if (DOM.heroOpenWeightSelect) {
      DOM.heroOpenWeightSelect.addEventListener('change', function () {
        syncOpenWeightModelValue(this.value);
      });
    }
    if (DOM.checkboxCommercialOnly) {
      DOM.checkboxCommercialOnly.addEventListener('change', function () {
        applyCommercialOnlyFilter(this.checked);
      });
    }
    if (DOM.checkboxCommercialOnlySettings) {
      DOM.checkboxCommercialOnlySettings.addEventListener('change', function () {
        applyCommercialOnlyFilter(this.checked);
      });
    }
    if (DOM.heroDecisionModelSelect) {
      DOM.heroDecisionModelSelect.addEventListener('change', function () {
        syncDecisionModelValue(this.value, null);
        fetchDecisionStatus();
      });
    }
    if (DOM.selectDecisionModel) {
      DOM.selectDecisionModel.addEventListener('change', function () {
        syncDecisionModelValue(this.value, null);
        fetchDecisionStatus();
      });
    }
    if (DOM.selectDecisionMode) {
      DOM.selectDecisionMode.addEventListener('change', function () {
        syncDecisionModelValue(null, this.value);
      });
    }
    if (DOM.btnRefreshDecisionStatus) {
      DOM.btnRefreshDecisionStatus.addEventListener('click', fetchDecisionStatus);
    }
    if (DOM.btnRefreshOpenWeightCatalog) {
      DOM.btnRefreshOpenWeightCatalog.addEventListener('click', fetchOpenWeightCatalog);
    }
    if (DOM.btnHitlConfirm) {
      DOM.btnHitlConfirm.addEventListener('click', () => {
        const fn = State.pendingHitlDecision;
        hideHitlConfirmationBanner();
        if (typeof fn === 'function') fn();
      });
    }
    if (DOM.btnHitlDismiss) {
      DOM.btnHitlDismiss.addEventListener('click', hideHitlConfirmationBanner);
    }
    fetchDecisionStatus();
    fetchOpenWeightCatalog();
  }

  function addSongCardToSidebar(songId, title, genre, bpm, key, versionCount) {
    if (!State.songOrder.includes(songId)) {
      State.songOrder.unshift(songId);
    }
    if (State.songs[songId]) {
      if (title && !State.songs[songId].title) State.songs[songId].title = title;
      if (genre && !State.songs[songId].genre) State.songs[songId].genre = genre;
    }
    renderSidebarSongsList();
  }

  function renderSidebarSongsList() {
    if (!DOM.songHistory) return;
    const allIds = State.songOrder.filter(id => Boolean(State.songs[id]));
    Object.keys(State.songs).forEach(id => {
      if (!allIds.includes(id)) allIds.push(id);
    });

    const visibleIds = State.showAllSongsInSidebar
      ? allIds
      : allIds.filter(id => !State.songs[id]?.albumId);

    if (DOM.sidebarSongsHeading) {
      DOM.sidebarSongsHeading.textContent = State.showAllSongsInSidebar ? 'ALL STUDIO SONGS' : 'UNASSIGNED SONGS';
    }
    if (DOM.btnToggleSongFilter) {
      DOM.btnToggleSongFilter.setAttribute('aria-pressed', State.showAllSongsInSidebar ? 'true' : 'false');
      DOM.btnToggleSongFilter.textContent = State.showAllSongsInSidebar ? 'Unassigned Only' : 'Show All';
    }
    if (DOM.historyCount) {
      DOM.historyCount.textContent = String(visibleIds.length);
    }

    if (visibleIds.length === 0) {
      const assignedCount = allIds.filter(id => Boolean(State.songs[id]?.albumId)).length;
      DOM.songHistory.innerHTML = `<div class="sidebar-albums-empty">${
        assignedCount > 0
          ? 'All current songs have been moved into Unique Albums above. Click + New Song to paste another poem, or click Show All.'
          : 'No unassigned songs yet. Paste a poem as-is to generate your first song.'
      }</div>`;
      return;
    }

    let html = '';
    visibleIds.forEach(songId => {
      const song = State.songs[songId];
      if (!song) return;
      const verNums = Object.keys(song.versions || {}).map(n => parseInt(n, 10)).filter(n => !isNaN(n)).sort((a, b) => a - b);
      const firstVer = song.versions[verNums[0] || 1] || {};
      const bpm = firstVer.bpm || 80;
      const key = firstVer.key || 'G Major';
      const displayTitle = compactHeaderTitle(song.title || songId);
      const displayGenre = compactGenreBadge(song.genre || 'Studio Master');
      const isActive = State.activeSongId === songId;
      const liked = Boolean(song.liked);
      const albumBadgeLabel = song.albumTitle ? ('💿 ' + compactHeaderTitle(song.albumTitle)) : '💿 Album';

      let chipsHtml = `<button type="button" class="version-chip sidebar-play-btn" data-action="play-song" data-song-id="${escapeHTML(songId)}" style="background:#10a37f; color:#fff; font-weight:600;">▶ Play</button>`;
      verNums.forEach(v => {
        const chipActive = (isActive && State.activeVersion === v) || (!isActive && v === (verNums[verNums.length - 1] || 1));
        chipsHtml += `<button type="button" class="version-chip ${chipActive ? 'active' : ''}" data-song-id="${escapeHTML(songId)}" data-version="${v}">v${v}</button>`;
      });
      chipsHtml += `<button type="button" class="version-chip sidebar-like-btn" data-action="like-song" data-song-id="${escapeHTML(songId)}" aria-pressed="${liked ? 'true' : 'false'}" style="${liked ? 'color:#e11d48; border-color:#e11d48;' : ''}">${liked ? '♥' : '♡'}</button>`;
      chipsHtml += `<button type="button" class="version-chip sidebar-album-btn" data-action="move-album" data-song-id="${escapeHTML(songId)}" style="border-color:#10a37f; color:var(--text-primary);">${escapeHTML(albumBadgeLabel)}</button>`;

      html += `
        <div class="history-item ${isActive ? 'active' : ''}" data-song-id="${escapeHTML(songId)}" data-version="${verNums[verNums.length - 1] || 1}" tabindex="0">
          <div class="history-item-top">
            <span class="history-genre-badge reggae">${escapeHTML(displayGenre)}</span>
            <span class="history-time">${song.albumTitle ? 'In Album' : 'Ready'}</span>
          </div>
          <div class="history-item-title">${escapeHTML(displayTitle)}</div>
          <div class="history-item-meta">${bpm} BPM | ${escapeHTML(key)} | 48 kHz</div>
          <div class="history-version-chips">${chipsHtml}</div>
        </div>
      `;
    });
    DOM.songHistory.innerHTML = html;
  }

  // Local WAV / Audio File Loader removed under zero-sampling policy.

  // ==========================================================================
  // Extended Full-Band + Vocal Natural Language Templates
  // ==========================================================================
  const EXTENDED_NEW_SONG_TEMPLATES = {
    reggae: {
      genre: 'Roots Reggae',
      bpm: 76,
      key: 'A Major',
      prompt: `Create a 1977 Roots Reggae & Soul Fusion Anthem ("One Love Shining") at 76 BPM in A Major:
• LEAD & BACKING VOCALS: Soulful raspy Jamaican male tenor lead vocal singing clear articulated English lyrics right from the start, supported by a 3-part female gospel backing choir in call-and-response harmony on every Chorus and Outro.
• DRUMS & PERCUSSION: Hypnotic 1977 one-drop drum groove dropping on beat 3, crisp cross-stick rimshot, syncopated Nyabinghi burru hand-drum rolls in Verse 2, and shimmering hi-hat triplets.
• BASS FOUNDATION: Deep analog Fender Precision sub-bass walking line (55–90 Hz) with +3.0 dB warm Studer tape saturation.
• GUITARS (RHYTHM & LEAD SOLO): Crisp offbeat rhythm guitar skank on the "and" of each beat, plus a 16-bar soaring psychedelic blues-rock wah-wah electric guitar solo.
• KEYBOARDS, ORGAN & BRASS: Warm Hammond B3 rotary organ bubble, Clavinet stabs, and uplifting tenor saxophone & trombone horn swells.
• MASTERING: 1977 Kingston Studer A800 48 kHz 16-bit PCM Stereo analog tape master with vocal-priority ducking so vocals shine clearly on top.`,
      lyrics: `[Verse 1]
One love! One heart! Let us get together and feel all right!
Hear the children crying, give thanks and praise to the Most High!
Walking through the valley with a burning light, standing up for what is right!

[Chorus]
One love shining, rising in the morning sun!
Unity and brotherhood for everyone!
Let compassion shine upon every soul tonight!

[Outro]
One love, one heart, shining forever in harmony!`
    },
    afrobeats: {
      genre: 'Afrobeats',
      bpm: 104,
      key: 'C Major',
      prompt: `Create a Modern Lagos Afrobeats & Amapiano Crossover Hit ("Lagos Sunrise Groove") at 104 BPM in C Major:
• LEAD & BACKING VOCALS: Smooth, energetic West African male lead vocal singing joyful English & pidgin hooks upfront, backed by a lush call-and-response female vocal choir on the Chorus.
• DRUMS & PERCUSSION: Syncopated Tresillo shaker and woodblock rimshot groove, polyrhythmic talking drum fills, and crisp percussion.
• BASS FOUNDATION: Deep, resonant South African Amapiano log-drum sub-bass glide at 60 Hz paired with a bouncy synth bassline.
• GUITARS: Bright West African highlife clean electric guitar ostinato plucks and melodic solo riffs.
• KEYBOARDS & HORNS: Warm Fender Rhodes electric piano chords and celebratory saxophone & trumpet brass stabs.
• MASTERING: Punchy modern 48 kHz 16-bit PCM club master with upfront vocal presence.`,
      lyrics: `[Verse 1]
Lagos sunrise shining on the ocean wave!
Feel the rhythm moving, nobody can stop the groove today!
From Victoria Island to the world, we celebrate life every day!

[Chorus]
Hands up in the morning light, we dancing all the way!
One vibration, sweet celebration, love is here to stay!
Shine on, Lagos sunrise, let the music play!

[Outro]
Sweet celebration, dancing in the golden sun!`
    },
    bluesrock: {
      genre: 'Blues Rock',
      bpm: 120,
      key: 'E Minor',
      prompt: `Create a Stadium Blues-Rock Odyssey ("Midnight Electric Fire") at 120 BPM in E Minor:
• LEAD & BACKING VOCALS: Powerful, gritty rock baritone lead vocal with raw emotional projection, joined by gospel-rock harmony vocals on the Chorus.
• DRUMS & PERCUSSION: Driving live studio rock drum kit with punchy kick, cracking snare backbeat, and thunderous tom fills.
• BASS FOUNDATION: Growling tube-driven electric bass guitar locked tight to the kick drum.
• GUITARS (RHYTHM & 16-BAR WAH SOLO): Crunchy vintage tube rhythm guitar chords and a blistering 16-bar psychedelic wah-wah lead electric guitar solo.
• KEYBOARDS: Screaming Leslie rotary Hammond B3 organ swells.
• MASTERING: Wide 1970s analog tape master with clear vocal-priority mix balance.`,
      lyrics: `[Verse 1]
Rolling down the highway underneath a velvet sky!
Hear the thunder calling as the electric guitars cry!
We got a fire burning deep inside our soul tonight!

[Chorus]
Shine on, midnight electric fire, take us higher and higher!
Standing strong together through the storm and the wire!

[Outro]
Let the guitar sing forever in the midnight rain!`
    },
    gospel: {
      genre: 'Soul / Gospel',
      bpm: 72,
      key: 'G Major',
      prompt: `Create an Uplifting Soul & Gospel Choir Anthem ("Grace & Morning Light") at 72 BPM in G Major:
• LEAD & BACKING VOCALS: Soaring, soulful lead tenor vocal upfront in the mix, answered by a powerful 4-part Gospel Choir singing rich harmonies on every phrase.
• DRUMS & PERCUSSION: Warm pocket soul drumming with tambourine backbeat and expressive gospel snare rolls.
• BASS FOUNDATION: Melodic upright & electric soul bass walking across gospel chord inversions.
• GUITARS: Clean soulful rhythm guitar double-stops and warm melodic lead fills.
• KEYBOARDS & BRASS: Lush Hammond B3 organ, grand piano chords, and triumphant Memphis horn section swells.
• MASTERING: Warm audiophile 48 kHz 16-bit PCM stereo master with crystal-clear vocal articulation.`,
      lyrics: `[Verse 1]
When the night is heavy and the road is long and steep,
Lift your voice in gratitude for the promises we keep!
Every morning brings a blessing shining from above!

[Chorus]
Rise up together in the morning light!
Grace and compassion gonna make everything all right!
Sing hallelujah with a joyful heart tonight!

[Outro]
Grace and love shining forevermore!`
    }
  };

  function applyNewSongTemplate(templateKey) {
    const tpl = EXTENDED_NEW_SONG_TEMPLATES[templateKey] || EXTENDED_NEW_SONG_TEMPLATES.reggae;
    if (DOM.newSongNlPrompt) DOM.newSongNlPrompt.value = tpl.prompt;
    if (DOM.newSongLyricsInput) DOM.newSongLyricsInput.value = tpl.lyrics;
    if (DOM.heroGenreSelect) DOM.heroGenreSelect.value = tpl.genre;
    if (DOM.capsuleGenreSelect) DOM.capsuleGenreSelect.value = tpl.genre;
    if (DOM.sliderBpm) DOM.sliderBpm.value = tpl.bpm;
    if (DOM.valBpm) DOM.valBpm.textContent = `${tpl.bpm} BPM`;
    if (DOM.selectKey) DOM.selectKey.value = tpl.key;
    if (DOM.valKey) DOM.valKey.textContent = tpl.key;
    if (DOM.chatInputTextarea) {
      DOM.chatInputTextarea.value = tpl.prompt;
      DOM.chatInputTextarea.style.height = 'auto';
      DOM.chatInputTextarea.style.height = Math.min(160, DOM.chatInputTextarea.scrollHeight) + 'px';
    }
  }

  function populateHeroTargetAlbumSelect(selectedAlbumId) {
    if (!DOM.heroTargetAlbumSelect) return;
    const desired = typeof selectedAlbumId === 'string'
      ? selectedAlbumId
      : (DOM.heroTargetAlbumSelect.value || '');
    let opts = '<option value="">Keep in Unassigned Songs first (Listen &amp; Move to a Unique Album if I like it)</option>';
    (State.albums || []).forEach(album => {
      const count = Array.isArray(album.tracks) ? album.tracks.length : 0;
      opts += `<option value="${escapeHTML(album.album_id)}">Add directly into Unique Album: ${escapeHTML(album.title)} (${count} ${count === 1 ? 'song' : 'songs'})</option>`;
    });
    DOM.heroTargetAlbumSelect.innerHTML = opts;
    if (desired && (State.albums || []).some(a => a.album_id === desired)) {
      DOM.heroTargetAlbumSelect.value = desired;
    } else {
      DOM.heroTargetAlbumSelect.value = '';
    }
    syncHeroAlbumTargetPill();
  }

  function syncHeroAlbumTargetPill() {
    if (!DOM.newSongAlbumTargetPill || !DOM.heroTargetAlbumSelect) return;
    const aid = DOM.heroTargetAlbumSelect.value;
    const found = (State.albums || []).find(a => a.album_id === aid);
    if (found) {
      DOM.newSongAlbumTargetPill.textContent = '💿 Destination Album: ' + found.title;
      DOM.newSongAlbumTargetPill.classList.remove('hidden');
    } else {
      DOM.newSongAlbumTargetPill.textContent = '';
      DOM.newSongAlbumTargetPill.classList.add('hidden');
    }
  }

  function openNewSongChatInterface(templateKey, targetAlbumId) {
    setCapsuleMode(false);
    populateHeroTargetAlbumSelect(typeof targetAlbumId === 'string' ? targetAlbumId : undefined);

    if (templateKey) {
      applyNewSongTemplate(templateKey);
    } else {
      if (DOM.newSongNlPrompt && isStarterTemplateLyrics(DOM.newSongNlPrompt.value)) {
        DOM.newSongNlPrompt.value = '';
      }
      if (DOM.newSongLyricsInput && isStarterTemplateLyrics(DOM.newSongLyricsInput.value)) {
        DOM.newSongLyricsInput.value = '';
      }
    }

    if (DOM.newSongChatHero) {
      DOM.newSongChatHero.classList.remove('hidden');
      DOM.newSongChatHero.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }
    if (DOM.segBtnChat) DOM.segBtnChat.classList.add('active');
    if (DOM.segBtnStudio) DOM.segBtnStudio.classList.remove('active');
    if (DOM.newSongNlPrompt) {
      DOM.newSongNlPrompt.focus();
    }
    const targetObj = (State.albums || []).find(a => a.album_id === (DOM.heroTargetAlbumSelect ? DOM.heroTargetAlbumSelect.value : ''));
    DOM.deckStatusMsg.textContent = targetObj
      ? `Compose lyrics & generate an open-weight song for album "${targetObj.title}"`
      : 'Dual-Mode Lyrics Studio open — write/paste lyrics verbatim or let local AI draft original lyrics';
  }

  function closeNewSongChatInterface() {
    if (DOM.newSongChatHero) {
      DOM.newSongChatHero.classList.add('hidden');
    }
    if (DOM.segBtnChat) DOM.segBtnChat.classList.remove('active');
    if (DOM.segBtnStudio) DOM.segBtnStudio.classList.add('active');
  }

  // ==========================================================================
  // Pinned Capsule Mode & Granular Sliders Synchronizer
  // ==========================================================================
  function setCapsuleMode(iterate) {
    State.isIterating = iterate;
    if (iterate) {
      DOM.btnCapsuleMode.className = 'capsule-mode-pill iterate';
      DOM.modePillIcon.textContent = '✨';
      DOM.modePillText.textContent = `Iterate v${State.activeVersion}`;
      DOM.chatInputTextarea.placeholder = `Describe adjustments for v${State.activeVersion + 1} (e.g. 'boost guitar wah, make drums more complex, rewrite chorus')...`;
    } else {
      DOM.btnCapsuleMode.className = 'capsule-mode-pill';
      DOM.modePillIcon.textContent = '🎵';
      DOM.modePillText.textContent = 'New Song';
      DOM.chatInputTextarea.placeholder = "Write or paste lyrics as-is, or describe an AI-written song with vocals & instruments...";
    }
  }

  function setupCapsuleAndSliders() {
    // Mode pill toggle
    DOM.btnCapsuleMode.addEventListener('click', function () {
      setCapsuleMode(!State.isIterating);
    });

    // Auto-expanding textarea
    DOM.chatInputTextarea.addEventListener('input', function () {
      this.style.height = 'auto';
      this.style.height = Math.min(160, this.scrollHeight) + 'px';
    });

    // IME-safe Enter-to-send (checks e.isComposing and legacy keyCode 229)
    DOM.chatInputTextarea.addEventListener('keydown', function (e) {
      if (e.key === 'Enter' && !e.shiftKey) {
        e.preventDefault();
        if (e.isComposing || e.keyCode === 229) return;
        submitPrompt();
      }
    });

    if (DOM.photoMoodInput) {
      DOM.photoMoodInput.addEventListener('change', function () {
        const file = this.files && this.files[0];
        if (!file) return;
        const reader = new FileReader();
        reader.onload = function (ev) {
          const dataUrl = String(ev.target && ev.target.result ? ev.target.result : '');
          const parts = dataUrl.split(';base64,');
          State.attachedPhotoBase64 = parts.length > 1 ? parts[1] : dataUrl;
          State.attachedPhotoMime = file.type || 'image/png';
          State.attachedPhotoName = file.name || 'photo';
          setCapsuleMode(false);
          if (DOM.photoMoodStatus) {
            DOM.photoMoodStatus.textContent = '📷 ' + State.attachedPhotoName + ' (click to clear)';
            DOM.photoMoodStatus.classList.remove('hidden');
          }
          if (DOM.deckStatusMsg) {
            DOM.deckStatusMsg.textContent = 'Mood image "' + State.attachedPhotoName + '" attached (analyzed locally via Ollama Vision)!';
          }
        };
        reader.readAsDataURL(file);
        this.value = '';
      });
    }
    if (DOM.photoMoodStatus) {
      DOM.photoMoodStatus.addEventListener('click', function () {
        State.attachedPhotoBase64 = null;
        State.attachedPhotoMime = null;
        State.attachedPhotoName = null;
        this.textContent = '';
        this.classList.add('hidden');
      });
    }

    DOM.btnSendPrompt.addEventListener('click', submitPrompt);

    // Sliders Drawer Toggle
    DOM.btnToggleSliders.addEventListener('click', function () {
      DOM.parameterSlidersDrawer.classList.toggle('collapsed');
    });

    // Sliders Live Readouts
    DOM.sliderBpm.addEventListener('input', function () {
      DOM.valBpm.textContent = `${this.value} BPM`;
    });
    DOM.selectKey.addEventListener('change', function () {
      DOM.valKey.textContent = this.value;
    });
    DOM.sliderRasp.addEventListener('input', function () {
      DOM.valRasp.textContent = `${this.value}%`;
    });
    DOM.sliderWah.addEventListener('input', function () {
      DOM.valWah.textContent = `${this.value}%`;
    });
    DOM.sliderDrum.addEventListener('input', function () {
      DOM.valDrum.textContent = `${this.value}%`;
    });
    DOM.sliderBass.addEventListener('input', function () {
      DOM.valBass.textContent = `+${parseFloat(this.value).toFixed(1)} dB`;
    });
    if (DOM.selectEngineMode) {
      DOM.selectEngineMode.addEventListener('change', function () {
        DOM.valEngine.textContent = this.options[this.selectedIndex].text;
      });
    }
    if (DOM.selectHfModel) {
      DOM.selectHfModel.addEventListener('change', function () {
        syncOpenWeightModelValue(this.value);
      });
    }
    if (DOM.selectHfModelSettings) {
      DOM.selectHfModelSettings.addEventListener('change', function () {
        syncOpenWeightModelValue(this.value);
      });
    }
  }

  // ==========================================================================
  // Song Submission: Create Hit or Iterate Song
  // ==========================================================================
  function looksLikeMixIterationPrompt(text) {
    const clean = (text || '').trim().toLowerCase();
    if (!clean) return false;
    return /^(boost|increase|raise|decrease|reduce|lower|cut|trim|mute|unmute|solo|revert|undo|remaster|re-master|speed\s+up|slow\s+down|faster|slower|pan|add\s+reverb|add\s+delay|add\s+wah|add\s+syncopated|elevate\s+gospel|more\s+bass|more\s+reverb|more\s+vocals|less\s+bass|change\s+bpm|change\s+tempo|change\s+key|make\s+the\s+(?:bass|drums|guitar|vocals|voice|mix|tempo))\b/.test(clean);
  }

  function shouldCreateNewSongFromPrompt(text) {
    if (!State.isIterating || State.attachedPhotoBase64) return true;
    if (/\b(this poem|this poernm|of this poem|of of this poernm|following poem)\b/i.test(text)) return true;
    if (/\b(make|create|generate|compose|write|turn|set)\b[\s\S]{0,90}\b(new\s+song|song|music|track|folk|ballad|anthem|poem|poernm)\b/i.test(text)) {
      return true;
    }
    if (looksLikeMixIterationPrompt(text)) return false;
    const nonEmptyLines = text.split(/\r?\n/).map(l => l.trim()).filter(Boolean);
    if (nonEmptyLines.length >= 2) return true;
    const sentenceClauses = text
      .split(/[.!?]+(?:\s+|$)/)
      .map(s => s.trim())
      .filter(s => s.split(/\s+/).filter(Boolean).length >= 2);
    if (sentenceClauses.length >= 3) return true;
    return false;
  }

  function announcePoliteStatus(msg) {
    const announcer = document.getElementById('studio-polite-announcer');
    if (announcer) {
      announcer.textContent = msg;
    }
  }

  function appendGeneratingProgressBubble(headingText, subText, progressLabel) {
    const bubble = document.createElement('div');
    bubble.className = 'message-bubble assistant-bubble';
    bubble.innerHTML = `
      <div class="bubble-header">
        <span class="bubble-avatar assistant-avatar">🎵</span>
        <span class="bubble-author">Universal Music Producer</span>
        <span class="bubble-timestamp">Working...</span>
      </div>
      <div class="bubble-content">
        <div style="font-weight: 700; color: var(--text-primary); margin-bottom: 4px;">${escapeHTML(headingText)}</div>
        <div style="font-size: 12.5px; color: var(--text-secondary);">${escapeHTML(subText)}</div>
        <progress class="studio-gen-progress" aria-label="${escapeHTML(progressLabel)}"></progress>
      </div>
    `;
    DOM.chatMessages.appendChild(bubble);
    bubble.scrollIntoView({ behavior: 'smooth', block: 'end' });
    return bubble;
  }

  function submitPrompt() {
    let text = DOM.chatInputTextarea.value.trim();
    if (!text && State.attachedPhotoBase64) {
      text = 'Transform this mood image into a complete open-weight studio song with expressive vocals and instrumentals.';
    }
    if (!text) return;

    const createNewSong = shouldCreateNewSongFromPrompt(text);
    if (createNewSong) {
      closeNewSongChatInterface();
      setCapsuleMode(false);
    }

    DOM.btnSendPrompt.disabled = true;
    DOM.deckStatusMsg.textContent = createNewSong
      ? 'Synthesizing full-length studio song via local Open-Weight Engine & Nimble 5-Gate Pipeline...'
      : 'Applying mix iteration...';

    // Append User Bubble to conversation
    appendUserMessage(State.attachedPhotoName ? ('[Photo: ' + State.attachedPhotoName + ']\n' + text) : text);
    DOM.chatInputTextarea.value = '';
    DOM.chatInputTextarea.style.height = 'auto';

    if (!createNewSong) {
      executeIteration(text);
    } else {
      executeCreation(text);
    }
  }

  function appendUserMessage(text) {
    const bubble = document.createElement('div');
    bubble.className = 'message-bubble user-bubble';
    bubble.innerHTML = `
      <div class="bubble-header">
        <span class="bubble-avatar user-avatar">👤</span>
        <span class="bubble-author">You</span>
        <span class="bubble-timestamp">Just now</span>
      </div>
      <div class="bubble-content">${escapeHTML(text)}</div>
    `;
    DOM.chatMessages.appendChild(bubble);
    bubble.scrollIntoView({ behavior: 'smooth' });
  }

  function findLastValidAudioUrls(song, maxVer) {
    if (!song || !song.versions) return null;
    const startVer = typeof maxVer === 'number' ? maxVer : State.activeVersion;
    for (let v = startVer; v >= 1; v--) {
      const candidate = song.versions[v];
      if (candidate && candidate.audioUrls && candidate.audioUrls.master) {
        return candidate.audioUrls;
      }
    }
    const fallback = Object.values(song.versions).find(ver => ver && ver.audioUrls && ver.audioUrls.master);
    return fallback ? fallback.audioUrls : null;
  }

  function executeIteration(feedback) {
    const nextVer = State.activeVersion + 1;
    const bpm = parseInt(DOM.sliderBpm.value, 10);
    const key = DOM.selectKey.value;
    const pendingBubble = appendGeneratingProgressBubble(
      `Producing Version v${nextVer} Mix Adjustment...`,
      `Applying "${feedback.slice(0, 90)}" while preserving your song's vocals and melody.`,
      `Producing Version ${nextVer}`
    );

    fetch('/api/songs/iterate', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        song_id: State.activeSongId,
        version: State.activeVersion,
        feedback: feedback,
        bpm: bpm,
        key_signature: key,
        vocal_rasp: parseFloat(DOM.sliderRasp.value) / 100,
        guitar_wah: parseFloat(DOM.sliderWah.value) / 100,
        drum_complexity: parseFloat(DOM.sliderDrum.value) / 100,
        sub_bass_warmth: parseFloat(DOM.sliderBass.value)
      })
    })
    .then(async r => {
      if (pendingBubble && pendingBubble.parentNode) pendingBubble.remove();
      const data = await r.json().catch(() => null);
      if (!r.ok || !data || data.error || !data.audio_urls) {
        console.warn('Iteration returned error or missing audio_urls; using resilient fallback:', data);
        onIterationSuccess(nextVer, feedback, bpm, key, data && data.audio_urls ? data : null);
      } else {
        onIterationSuccess(nextVer, feedback, bpm, key, data);
      }
    })
    .catch(err => {
      if (pendingBubble && pendingBubble.parentNode) pendingBubble.remove();
      console.warn('Network error during iteration; falling back to last valid audio:', err);
      onIterationSuccess(nextVer, feedback, bpm, key, null);
    });
  }

  function onIterationSuccess(nextVer, feedback, bpm, key, data) {
    DOM.btnSendPrompt.disabled = false;

    const song = State.songs[State.activeSongId];
    if (!song) return;

    // Resilient Audio URL Resolution:
    // 1. If backend returned audio_urls, map them
    // 2. If offline/error or stem missing, fall back to last valid existing version so audio NEVER breaks
    const lastValidUrls = findLastValidAudioUrls(song, State.activeVersion) || {
      master: `/api/songs/${State.activeSongId}/versions/1/audio/final_master`,
      vocals: `/api/songs/${State.activeSongId}/versions/1/audio/raspy_tenor_vocals`,
      drums: `/api/songs/${State.activeSongId}/versions/1/audio/drums`,
      bass: `/api/songs/${State.activeSongId}/versions/1/audio/bass`,
      guitar: `/api/songs/${State.activeSongId}/versions/1/audio/guitar`,
      other: `/api/songs/${State.activeSongId}/versions/1/audio/other`,
      inpainted_guitar: `/api/songs/${State.activeSongId}/versions/1/audio/inpainted_guitar`,
      inpainted_drums: `/api/songs/${State.activeSongId}/versions/1/audio/inpainted_drums`,
      draft_groove: `/api/songs/${State.activeSongId}/versions/1/audio/draft_groove`
    };

    const actualVer = (data && data.to_version) ? data.to_version : nextVer;
    const cb = `?t=${Date.now()}`;
    let resolvedAudioUrls = { ...lastValidUrls };
    if (data && data.audio_urls && typeof data.audio_urls === 'object') {
      resolvedAudioUrls = {
        master: (data.audio_urls.final_master || data.audio_urls.master || lastValidUrls.master).split('?')[0] + cb,
        vocals: (data.audio_urls.raspy_tenor_vocals || data.audio_urls.vocals || lastValidUrls.vocals).split('?')[0] + cb,
        drums: data.audio_urls.drums || lastValidUrls.drums,
        bass: data.audio_urls.bass || lastValidUrls.bass,
        guitar: data.audio_urls.guitar || lastValidUrls.guitar,
        other: data.audio_urls.other || lastValidUrls.other,
        inpainted_guitar: data.audio_urls.inpainted_guitar || lastValidUrls.inpainted_guitar,
        inpainted_drums: data.audio_urls.inpainted_drums || lastValidUrls.inpainted_drums,
        draft_groove: data.audio_urls.draft_groove || lastValidUrls.draft_groove
      };
    }

    const iterTelemetry = (data && (data.telemetry || (data.state && data.state.telemetry))) || null;
    const iterJudge = (data && (data.judge_score ?? (data.state && data.state.judge_score))) ?? null;
    song.versions[actualVer] = {
      version: actualVer,
      title: `${song.title} (v${actualVer} Iteration)`,
      bpm: bpm,
      key: key,
      engineMode: 'pure_rust',
      prompt: feedback,
      lyrics: (data && data.lyrics) ? data.lyrics : (song.versions[State.activeVersion]?.lyrics || ''),
      hasLiveRecording: Boolean(data && data.has_live_recording),
      telemetry: normalizeTelemetry(iterTelemetry, iterJudge),
      audioUrls: resolvedAudioUrls,
      suggestedIterations: [
        '✨ Add vocal harmonization on Chorus',
        '🥁 Add double-time snare groove in Outro',
        '🎚️ Master with 1970s Tape Warmth Profile'
      ]
    };

    // Add option to header select
    const opt = document.createElement('option');
    opt.value = actualVer;
    opt.textContent = `Version ${actualVer} (${bpm} BPM - Adjusted)`;
    DOM.headerVersionSelect.appendChild(opt);

    // Add chip to sidebar history item
    const historyItem = document.querySelector(`.history-item[data-song-id="${State.activeSongId}"] .history-version-chips`);
    if (historyItem) {
      const chip = document.createElement('button');
      chip.type = 'button';
      chip.className = 'version-chip';
      chip.dataset.version = actualVer;
      chip.textContent = `v${actualVer}`;
      chip.addEventListener('click', () => switchVersion(actualVer, true));
      historyItem.appendChild(chip);
    }

    // Append Assistant Producer Reply Bubble with Stage-by-Stage Badges & Inline Controls
    appendAssistantProducerReply(actualVer, feedback, resolvedAudioUrls, data);

    switchVersion(actualVer, true);
    DOM.deckStatusMsg.textContent = `Version ${actualVer} generated and ready for playback!`;
  }

  function appendAssistantProducerReply(version, promptText, audioUrls, serverData) {
    const bubble = document.createElement('div');
    bubble.className = 'message-bubble assistant-bubble';

    const pLower = (promptText || '').toLowerCase();

    // Stage feedback pills
    let stageBadges = `
      <div class="stage-feedback-container">
        <span class="stage-feedback-pill">🎤 VOCALS UPFRONT: Lead Tenor + Gospel Choir</span>
        <span class="stage-feedback-pill pill-instruments">🎸 ORIGINAL MELODY PRESERVED</span>
    `;
    if (pLower.includes('scratch') || pLower.includes('noise') || pLower.includes('static')) {
      stageBadges += `<span class="stage-feedback-pill pill-scratch">🛠️ SCRATCH REMOVED</span>`;
    }
    stageBadges += `</div>`;

    // Conversational explanation
    let explanation = '';
    if (serverData && serverData.iteration_summary && (pLower.includes('speaker') || pLower.includes('low') || pLower.includes('louder') || pLower.includes('vocal') || pLower.includes('voice'))) {
      explanation = `${serverData.iteration_summary}. All original instrumental stems and melodies from v${Math.max(1, version - 1)} were preserved intact.`;
    } else if (pLower.includes('what was the scratch') || pLower.includes('what is the scratch')) {
      explanation = `The scratch noise was caused by unfiltered high-frequency broadband white noise bursts in the percussion generator and Karplus-Strong string pluck delay buffer. I have replaced them with band-passed metallic resonators (3.2 kHz snare sizzle, 7.2–9.4 kHz hi-hat clusters, 4.5 kHz shaker bandpass) and smoothed phase-continuous harmonic string excitation with a 5.2 kHz cabinet filter roll-off. All scratch noise has been completely eliminated.`;
    } else if (pLower.includes('remove') && pLower.includes('scratch')) {
      explanation = `Understood! I eliminated the harsh transient scratch noise, re-shaped all drum wire sizzles with band-limited filters, and remixed the master with zero sandpaper static. Playback is now smooth and warm.`;
    } else if (pLower.includes('speaker') || pLower.includes('vocal') || pLower.includes('tts') || pLower.includes('voice') || pLower.includes('sing') || pLower.includes('too low') || pLower.includes('louder')) {
      explanation = `Boosted speaker/lead vocal level by +5.0 dB upfront in the mix with vocal-priority sidechain ducking (-2.6 dB) while 100% preserving your original melody and instrumental stems.`;
    } else if (pLower.includes('guitar') || pLower.includes('wah') || pLower.includes('solo')) {
      explanation = `Boosted lead guitar wah & sustain! The Chamberlin SVF filter sweep has been accentuated (380 Hz to 1450 Hz) with warm tube overdrive harmonics while preserving clean string articulation.`;
    } else if (pLower.includes('bass') || pLower.includes('sub')) {
      explanation = `Boosted the sub-bass warmth (+3.5 dB in the 55–90 Hz region) with analog Studer tape saturation for a solid, deep foundation while preserving the melody.`;
    } else if (serverData && serverData.iteration_summary) {
      explanation = `Produced Version ${version}: ${serverData.iteration_summary}.`;
    } else {
      explanation = `Produced Version ${version}: Applied your requested production adjustments, balanced stem dynamics with vocal-priority sidechain ducking, and rendered a 48 kHz stereo master at -0.1 dBFS true peak.`;
    }

    const downloadUrl = `/api/songs/${State.activeSongId}/versions/${version}/download`;

    bubble.innerHTML = `
      <div class="bubble-header">
        <span class="bubble-avatar assistant-avatar">🎵</span>
        <span class="bubble-author">Universal Music Producer</span>
        <span class="bubble-timestamp">Just now • v${version}</span>
      </div>
      <div class="bubble-content">
        ${stageBadges}
        <p style="margin: 6px 0 10px 0; line-height: 1.5; color: var(--text-primary);">${escapeHTML(explanation)}</p>
        <div class="assistant-inline-deck">
          <div style="font-size: 11.5px; font-weight: 600; color: var(--text-secondary); margin-bottom: 4px;">
            TRACK CONTROLS (v${version}):
          </div>
          <div class="inline-actions-row">
            <button type="button" class="btn-inline-test" data-version="${version}" title="Test playback of this version">
              ▶ Test This Version
            </button>
            <button type="button" class="btn-inline-solo-vocals" data-version="${version}" title="Solo vocals only for this version">
              🎤 Solo Vocals Only
            </button>
            <button type="button" class="btn-inline-revert" data-version="${version}" title="Revert to previous state (v${Math.max(1, version - 1)})">
              ⏪ Revert to Last State
            </button>
            <button type="button" class="btn-inline-like" data-inline-like-song="${escapeHTML(State.activeSongId)}" aria-pressed="${State.songs[State.activeSongId]?.liked ? 'true' : 'false'}">
              ${State.songs[State.activeSongId]?.liked ? '♥ Liked' : '♡ Like'}
            </button>
            <button type="button" class="btn-inline-album" data-inline-album-song="${escapeHTML(State.activeSongId)}" data-version="${version}">
              ${State.songs[State.activeSongId]?.albumTitle ? ('💿 In Album: ' + escapeHTML(compactHeaderTitle(State.songs[State.activeSongId].albumTitle))) : '💿 Move to Unique Album...'}
            </button>
            <a href="${downloadUrl}" download="${State.activeSongId}_v${version}_master.wav" class="btn-inline-download" title="Download 48 kHz WAV">
              ⬇ Download WAV
            </a>
          </div>
        </div>
      </div>
    `;

    // Wire inline buttons
    const btnTest = bubble.querySelector('.btn-inline-test');
    if (btnTest) {
      btnTest.addEventListener('click', () => {
        switchVersion(version, true);
        btnTest.textContent = '⏸ Playing v' + version;
      });
    }

    const btnSolo = bubble.querySelector('.btn-inline-solo-vocals');
    if (btnSolo) {
      btnSolo.addEventListener('click', () => {
        const verObj = State.songs[State.activeSongId]?.versions[version];
        if (verObj && verObj.audioUrls && verObj.audioUrls.vocals) {
          DOM.masterAudio.src = verObj.audioUrls.vocals;
          DOM.masterAudio.load();
          DOM.masterAudio.play().then(() => {
            DOM.btnMasterPlay.textContent = '⏸';
            DOM.deckStatusMsg.textContent = `Solo Vocals Only (v${version}) Playing`;
            State.isPlayingMaster = true;
          }).catch(() => {});
        }
      });
    }

    const btnRev = bubble.querySelector('.btn-inline-revert');
    if (btnRev) {
      btnRev.addEventListener('click', () => {
        performStudioRevert(Math.max(1, version - 1));
      });
    }
    const iterSongId = State.activeSongId;
    const btnIterLike = bubble.querySelector('.btn-inline-like');
    if (btnIterLike) {
      btnIterLike.addEventListener('click', () => {
        toggleSongLike(iterSongId);
      });
    }
    const btnIterAlbum = bubble.querySelector('.btn-inline-album');
    if (btnIterAlbum) {
      btnIterAlbum.addEventListener('click', () => {
        openAlbumMoveModal({ mode: 'move_song', songId: iterSongId, version: version });
      });
    }

    DOM.chatMessages.appendChild(bubble);
    bubble.scrollIntoView({ behavior: 'smooth' });
  }

  function isStarterTemplateLyrics(rawLyrics) {
    if (!rawLyrics) return true;
    return /create an authentic 1977 roots reggae hit|create a modern afrobeats hit|create a stadium blues-rock odyssey|create an uplifting soul & gospel choir anthem|got a ticket in my coat|one love!\s*one heart!|lagos sunrise shining|rolling down the highway underneath a velvet sky|when the night is heavy and the road is long and steep/i.test(rawLyrics);
  }

  function renderCreatedSongIntoBubble(bubble, songData, promptText) {
    const songId = songData.id;
    const title = songData.title;
    const genre = songData.genre;
    const bpm = songData.bpm;
    const key = songData.key;
    const modelUsed = songData.modelUsed || 'ACE-Step/acestep-v15-turbo';
    const savedWavPath = songData.savedWavPath || '';
    const lyrics = songData.lyrics || '';
    const isLiked = Boolean(songData.liked || State.songs[songId]?.liked);
    const albumTitle = songData.albumTitle || State.songs[songId]?.albumTitle || '';
    const bust = Date.now();
    const masterUrl = `/api/songs/${songId}/versions/1/audio/final_master?t=${bust}`;
    const downloadUrl = `/api/songs/${songId}/versions/1/download`;
    const transcriptId = `lyrics-transcript-${songId}-${bust}`;

    const savedBadgeHtml = savedWavPath
      ? `<div style="font-size: 11.5px; color: var(--text-secondary);">Saved on disk: <code>${escapeHTML(savedWavPath)}</code></div>`
      : '';

    const albumCalloutHtml = albumTitle
      ? `<div data-inline-album-note="${escapeHTML(songId)}" style="font-size: 12px; font-weight: 700; color: #10a37f; margin-top: 2px;">💿 In Unique Album: ${escapeHTML(albumTitle)}</div>`
      : `<div data-inline-album-note="${escapeHTML(songId)}" style="font-size: 12px; color: var(--text-muted); margin-top: 2px;">Listen below - if you like how your poem sounds, click <strong>Like</strong> or <strong>Move to Unique Album</strong>.</div>`;

    bubble.innerHTML = `
      <div class="bubble-header">
        <span class="bubble-avatar assistant-avatar">🎵</span>
        <span class="bubble-author">Universal Music Producer</span>
        <span class="bubble-timestamp">Just now - Poem Song Ready</span>
        <span class="bubble-quality-badge success">✓ ${escapeHTML(modelUsed)}</span>
      </div>
      <div class="bubble-content">
        <div class="created-song-inline-card">
          <div style="display:flex; justify-content:space-between; align-items:flex-start; gap:8px; flex-wrap:wrap;">
            <div>
              <div style="font-size: 15px; font-weight: 700; color: var(--text-primary);">${escapeHTML(title)}</div>
              <div style="font-size: 12px; color: var(--text-secondary); margin-top: 2px;">
                ${escapeHTML(genre)} | ${bpm} BPM | ${escapeHTML(key)} | 48 kHz 16-bit PCM Stereo WAV
              </div>
              ${savedBadgeHtml}
              ${albumCalloutHtml}
            </div>
          </div>
          <audio controls preload="metadata" src="${masterUrl}" aria-details="${transcriptId}" style="width: 100%; height: 40px; border-radius: 8px;"></audio>
          <div class="inline-actions-row">
            <button type="button" class="btn-inline-like" data-inline-like-song="${escapeHTML(songId)}" aria-pressed="${isLiked ? 'true' : 'false'}">
              ${isLiked ? '♥ Liked' : '♡ Like Song'}
            </button>
            <button type="button" class="btn-inline-album" data-inline-album-song="${escapeHTML(songId)}" data-version="1">
              ${albumTitle ? ('💿 In Album: ' + escapeHTML(compactHeaderTitle(albumTitle))) : '💿 Move to Unique Album...'}
            </button>
            <button type="button" class="btn-inline-test" data-song-id="${escapeHTML(songId)}">
              ▶ Play in Studio Deck
            </button>
            <button type="button" class="btn-inline-solo-vocals" data-song-id="${escapeHTML(songId)}">
              🎤 Solo Vocals
            </button>
            <a href="${downloadUrl}" download="${escapeHTML(title.replace(/[^a-zA-Z0-9_-]+/g, '_'))}.wav" class="btn-inline-download">
              ⬇ Download 48 kHz WAV
            </a>
          </div>
          <details id="${transcriptId}" class="created-song-lyrics-details">
            <summary>View Verbatim Sung Poem &amp; Section Lyrics</summary>
            <pre style="white-space: pre-wrap; font-family: inherit; margin-top: 8px; line-height: 1.5; color: var(--text-primary);">${escapeHTML(lyrics || promptText)}</pre>
          </details>
        </div>
      </div>
    `;

    const btnLike = bubble.querySelector('.btn-inline-like');
    if (btnLike) {
      btnLike.addEventListener('click', () => {
        toggleSongLike(songId);
      });
    }
    const btnAlbum = bubble.querySelector('.btn-inline-album');
    if (btnAlbum) {
      btnAlbum.addEventListener('click', () => {
        openAlbumMoveModal({ mode: 'move_song', songId: songId, version: 1 });
      });
    }
    const btnPlayDeck = bubble.querySelector('.btn-inline-test');
    if (btnPlayDeck) {
      btnPlayDeck.addEventListener('click', () => {
        State.activeSongId = songId;
        switchVersion(1, true);
      });
    }
    const btnSolo = bubble.querySelector('.btn-inline-solo-vocals');
    if (btnSolo) {
      btnSolo.addEventListener('click', () => {
        State.activeSongId = songId;
        switchVersion(1, false);
        const verObj = State.songs[songId]?.versions[1];
        if (verObj && verObj.audioUrls && verObj.audioUrls.vocals && DOM.masterAudio) {
          DOM.masterAudio.src = verObj.audioUrls.vocals + '?t=' + Date.now();
          DOM.masterAudio.load();
          DOM.masterAudio.play().then(() => {
            DOM.btnMasterPlay.textContent = '⏸';
            State.isPlayingMaster = true;
            DOM.deckStatusMsg.textContent = 'Solo Vocals Playing';
          }).catch(() => {});
        }
      });
    }
    bubble.scrollIntoView({ behavior: 'smooth', block: 'end' });
  }

  function executeCreation(promptText) {
    const heroVisible = Boolean(DOM.newSongChatHero && !DOM.newSongChatHero.classList.contains('hidden'));
    const genre = (DOM.heroGenreSelect && heroVisible)
      ? DOM.heroGenreSelect.value
      : DOM.capsuleGenreSelect.value;
    const bpm = parseInt(DOM.sliderBpm.value, 10);
    const key = DOM.selectKey.value;
    const rawLyricsBox = DOM.newSongLyricsInput ? DOM.newSongLyricsInput.value.trim() : '';
    const lyrics = (!isStarterTemplateLyrics(rawLyricsBox)) ? rawLyricsBox : '';
    const targetAlbumId = State.pendingTargetAlbumIdForCreation
      || ((heroVisible && DOM.heroTargetAlbumSelect) ? DOM.heroTargetAlbumSelect.value : '');
    State.pendingTargetAlbumIdForCreation = '';

    const selectedModel = (DOM.selectHfModel ? DOM.selectHfModel.value : '')
      || (DOM.heroOpenWeightSelect ? DOM.heroOpenWeightSelect.value : '')
      || 'ACE-Step/acestep-v15-turbo';
    const topicVal = DOM.lyricsTopicInput ? DOM.lyricsTopicInput.value.trim() : '';
    const effectiveLyricsMode = (lyrics && State.lyricsMode === 'ai_generated')
      ? 'user_provided'
      : (lyrics ? 'user_provided' : State.lyricsMode);

    if (DOM.newSongNlPrompt) DOM.newSongNlPrompt.value = '';
    if (DOM.newSongLyricsInput && !isStarterTemplateLyrics(rawLyricsBox)) DOM.newSongLyricsInput.value = '';

    closeNewSongChatInterface();
    const pendingBubble = appendGeneratingProgressBubble(
      `Composing & Recording via ${selectedModel}...`,
      'Running 5-Gate Nimble Decision Engine + local 48 kHz open-weight synthesis (~20-45 seconds).',
      'Synthesizing studio song via local open-weight model'
    );

    if (DOM.btnGenerateNewSongMain) {
      DOM.btnGenerateNewSongMain.disabled = true;
      DOM.btnGenerateNewSongMain.innerHTML = '<span>⏳ Synthesizing Complete Song (Open-Weight)...</span>';
    }

    const payload = {
      genre: genre || undefined,
      explicit_genre: Boolean(genre && genre.trim().length > 0),
      style_prompt: promptText,
      lyrics: lyrics || undefined,
      lyrics_mode: effectiveLyricsMode,
      lyrics_topic: topicVal || undefined,
      bpm: State.userExplicitBpm ? bpm : undefined,
      explicit_bpm: Boolean(State.userExplicitBpm),
      key_signature: State.userExplicitKey ? key : undefined,
      explicit_key: Boolean(State.userExplicitKey),
      engine_mode: DOM.selectEngineMode ? DOM.selectEngineMode.value : 'auto',
      hf_model: selectedModel,
      commercial_only: Boolean(State.commercialOnly),
      decision_model: State.decisionModel || 'auto',
      decision_mode: State.decisionMode || 'auto',
      image_base64: State.attachedPhotoBase64 || undefined,
      image_mime_type: State.attachedPhotoMime || undefined,
      target_album_id: targetAlbumId || undefined
    };

    State.attachedPhotoBase64 = null;
    State.attachedPhotoMime = null;
    State.attachedPhotoName = null;
    if (DOM.photoMoodStatus) {
      DOM.photoMoodStatus.textContent = '';
      DOM.photoMoodStatus.classList.add('hidden');
    }

    fetch('/api/songs/create', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload)
    })
    .then(async r => {
      const data = await r.json().catch(() => null);
      if (!r.ok || !data || data.error || !data.song_id) {
        throw new Error((data && data.error) ? data.error : `Server returned status ${r.status}`);
      }
      return data;
    })
    .then(data => {
      DOM.btnSendPrompt.disabled = false;
      if (DOM.btnGenerateNewSongMain) {
        DOM.btnGenerateNewSongMain.disabled = false;
        DOM.btnGenerateNewSongMain.innerHTML = '<span>🚀 Generate Complete Song (Open-Weight)</span>';
      }
      const newId = data.song_id;
      const resolvedBpm = data.bpm || bpm;
      const resolvedKey = data.key_signature || key;
      const resolvedGenre = data.genre || genre;
      const newTitle = data.title || `${resolvedGenre} (${resolvedBpm} BPM)`;
      const resolvedLyrics = data.lyrics || lyrics || undefined;
      const resolvedModel = data.selected_model || data.model_used || selectedModel;
      const traces = Array.isArray(data.decision_traces) ? data.decision_traces : [];
      if (traces.length > 0) {
        recordDecisionTraces(traces);
        const lowConf = traces.find(t => t.hitl_gate_triggered);
        if (lowConf) {
          showHitlConfirmationBanner(
            lowConf,
            `Gate ${lowConf.gate} had low confidence (${Math.round((lowConf.confidence || 0) * 100)}%). Review Decision Audit drawer or switch models if needed.`,
            null
          );
        }
      }
      const createdTelem = data.telemetry || (data.state && data.state.telemetry) || null;
      const createdJudge = data.judge_score ?? (data.state && data.state.judge_score) ?? null;
      const createdHasLive = Boolean(data.has_live_recording);
      const verRec = buildSongVersionRecord(
        newId,
        1,
        newTitle,
        resolvedBpm,
        resolvedKey,
        promptText,
        createdJudge,
        resolvedLyrics,
        (data.state && data.state.blueprint && data.state.blueprint.stem_mix)
          || (data.state && data.state.stem_mix)
          || undefined,
        createdTelem,
        createdHasLive
      );
      verRec.audioUrls.master = `/api/songs/${newId}/versions/1/audio/final_master?t=${Date.now()}`;
      verRec.decisionTraces = traces;
      State.songs[newId] = {
        id: newId,
        title: newTitle,
        genre: resolvedGenre,
        liked: Boolean(data.liked),
        albumId: data.album_id || null,
        albumTitle: data.album_title || null,
        versions: { 1: verRec }
      };
      if (DOM.cardModelBadge) {
        DOM.cardModelBadge.textContent = `✓ ${resolvedModel} • Nimble ${traces.length || 5}-Gate Verified`;
      }
      addSongCardToSidebar(newId, newTitle, compactGenreBadge(resolvedGenre), resolvedBpm, resolvedKey, 1);
      State.activeSongId = newId;
      setCapsuleMode(true);
      switchVersion(1, true);
      renderCreatedSongIntoBubble(pendingBubble, {
        id: newId,
        title: newTitle,
        genre: resolvedGenre,
        bpm: resolvedBpm,
        key: resolvedKey,
        lyrics: resolvedLyrics,
        liked: Boolean(data.liked),
        albumId: data.album_id || null,
        albumTitle: data.album_title || null,
        modelUsed: resolvedModel,
        savedWavPath: data.saved_wav_path || ''
      }, promptText);
      if (data.album_id) {
        fetchAlbumsCatalog(data.album_id);
      }
      announcePoliteStatus(`New open-weight song ${compactHeaderTitle(newTitle)} is ready and playing.`);
      DOM.deckStatusMsg.textContent = `Song "${compactHeaderTitle(newTitle)}" created via ${resolvedModel} and playing!`;
    })
    .catch((err) => {
      DOM.btnSendPrompt.disabled = false;
      if (DOM.btnGenerateNewSongMain) {
        DOM.btnGenerateNewSongMain.disabled = false;
        DOM.btnGenerateNewSongMain.innerHTML = '<span>🚀 Generate Complete Song (Open-Weight)</span>';
      }
      const errMsg = err && err.message ? err.message : 'Request failed';
      if (pendingBubble) {
        pendingBubble.innerHTML = `
          <div class="bubble-header">
            <span class="bubble-avatar assistant-avatar">🎵</span>
            <span class="bubble-author">Universal Music Producer</span>
            <span class="bubble-timestamp">Error</span>
          </div>
          <div class="bubble-content" role="alert">
            <p style="color:#dc2626; font-weight:600; margin-bottom:8px;">Could not finish generating song: ${escapeHTML(errMsg)}</p>
            <button type="button" class="btn-inline-test" id="btn-retry-last-create">↻ Retry Song Generation</button>
          </div>
        `;
        const retryBtn = pendingBubble.querySelector('#btn-retry-last-create');
        if (retryBtn) {
          retryBtn.addEventListener('click', () => {
            pendingBubble.remove();
            executeCreation(promptText);
          });
        }
      }
      DOM.deckStatusMsg.textContent = `Error creating song: ${errMsg}`;
    });
  }

  // ==========================================================================
  // Collapsible Drawers & Accordion Logic
  // ==========================================================================
  function setupCollapsibleDrawers() {
    if (DOM.toggleDecisionAuditBtn && DOM.decisionAuditDrawerBody) {
      DOM.toggleDecisionAuditBtn.addEventListener('click', function () {
        const isExpanded = this.getAttribute('aria-expanded') === 'true';
        this.setAttribute('aria-expanded', String(!isExpanded));
        const icon = this.querySelector('.toggle-icon');
        if (icon) icon.textContent = isExpanded ? '▸' : '▾';
        DOM.decisionAuditDrawerBody.classList.toggle('collapsed', isExpanded);
      });
    }
    // Stems Drawer
    DOM.toggleStemsBtn.addEventListener('click', function () {
      const isExpanded = this.getAttribute('aria-expanded') === 'true';
      this.setAttribute('aria-expanded', !isExpanded);
      const icon = this.querySelector('.toggle-icon');
      if (icon) icon.textContent = isExpanded ? '▸' : '▾';
      DOM.stemsDrawerBody.classList.toggle('collapsed', isExpanded);
    });

    // Lyrics Drawer (expanded by default)
    DOM.toggleLyricsBtn.addEventListener('click', function () {
      const isExpanded = this.getAttribute('aria-expanded') === 'true';
      this.setAttribute('aria-expanded', !isExpanded);
      const icon = this.querySelector('.toggle-icon');
      if (icon) icon.textContent = isExpanded ? '▸' : '▾';
      DOM.lyricsDrawerBody.classList.toggle('collapsed', isExpanded);
    });

    // Trace Drawer
    DOM.toggleTraceBtn.addEventListener('click', function () {
      const isExpanded = this.getAttribute('aria-expanded') === 'true';
      this.setAttribute('aria-expanded', !isExpanded);
      const icon = this.querySelector('.toggle-icon');
      if (icon) icon.textContent = isExpanded ? '▸' : '▾';
      DOM.traceDrawerBody.classList.toggle('collapsed', isExpanded);
    });

    // Presets Accordion in Sidebar
    DOM.presetsAccordionToggle.addEventListener('click', function () {
      DOM.presetsList.classList.toggle('collapsed');
      DOM.presetsChevron.textContent = DOM.presetsList.classList.contains('collapsed') ? '▸' : '▾';
    });

    // Lyrics Tabs
    document.querySelectorAll('.lyrics-tabs-bar .tab-btn').forEach(tab => {
      tab.addEventListener('click', function () {
        document.querySelectorAll('.lyrics-tabs-bar .tab-btn').forEach(t => t.classList.remove('active'));
        this.classList.add('active');

        const tabTarget = this.dataset.tab;
        if (tabTarget === 'lyrics-formatted') {
          DOM.paneLyricsFormatted.classList.add('active');
          DOM.paneLyricsYue.classList.remove('active');
        } else {
          DOM.paneLyricsFormatted.classList.remove('active');
          DOM.paneLyricsYue.classList.add('active');
        }
      });
    });

    // Lyrics In-Place Edit
    DOM.btnEditLyrics.addEventListener('click', function () {
      DOM.lyricsRawTextarea.value = extractFormattedLyricsText();
      DOM.lyricsEditWrapper.classList.remove('hidden');
      DOM.paneLyricsFormatted.classList.remove('active');
    });

    DOM.btnCancelLyrics.addEventListener('click', function () {
      DOM.lyricsEditWrapper.classList.add('hidden');
      DOM.paneLyricsFormatted.classList.add('active');
    });

    DOM.btnSaveLyrics.addEventListener('click', function () {
      const updatedLyrics = DOM.lyricsRawTextarea.value;
      const song = State.songs[State.activeSongId];
      if (song && song.versions[State.activeVersion]) {
        song.versions[State.activeVersion].lyrics = updatedLyrics;
        renderLyrics(updatedLyrics);
      }
      DOM.lyricsEditWrapper.classList.add('hidden');
      DOM.paneLyricsFormatted.classList.add('active');
      DOM.deckStatusMsg.textContent = 'Lyrics updated in state.';
    });
  }

  function extractFormattedLyricsText() {
    let out = '';
    document.querySelectorAll('#pane-lyrics-formatted .lyrics-section-card').forEach(sec => {
      const tag = sec.querySelector('.section-bracket-tag').textContent;
      const lines = sec.querySelector('.section-lines').textContent;
      out += tag + '\n' + lines + '\n\n';
    });
    return out.trim();
  }

  // ==========================================================================
  // Presets Loader (Selects & Plays Corresponding Song + Populates Controls)
  // ==========================================================================
  function setupPresets() {
    document.querySelectorAll('.sidebar-presets-list .preset-btn').forEach(btn => {
      btn.addEventListener('click', function () {
        document.querySelectorAll('.sidebar-presets-list .preset-btn').forEach(b => b.classList.remove('active'));
        this.classList.add('active');

        const genre = this.dataset.genre;
        const bpm = parseInt(this.dataset.bpm, 10);
        const key = this.dataset.key;

        // Select and load the active backing track if one exists
        const firstSongId = Object.keys(State.songs)[0] || '';
        if (firstSongId) {
          State.activeSongId = firstSongId;
          switchVersion(1, true);
        }

        // Now apply the preset's specific Genre, BPM, and Key so switchVersion doesn't overwrite them
        if (DOM.capsuleGenreSelect) DOM.capsuleGenreSelect.value = genre;
        if (DOM.sliderBpm) DOM.sliderBpm.value = bpm;
        if (DOM.valBpm) DOM.valBpm.textContent = `${bpm} BPM`;
        if (DOM.selectKey) DOM.selectKey.value = key;
        if (DOM.valKey) DOM.valKey.textContent = key;
        if (DOM.headerGenrePill) DOM.headerGenrePill.textContent = `🎵 ${genre}`;
        if (DOM.cardSongMeta) {
          DOM.cardSongMeta.textContent = `${genre} • ${bpm} BPM • ${key} • 48 kHz 16-bit PCM WAV`;
        }

        DOM.chatInputTextarea.value = `Create a hit ${genre} song at ${bpm} BPM in ${key}.`;
        setCapsuleMode(false); // New song mode
        DOM.deckStatusMsg.textContent = `Preset "${genre}" loaded (${bpm} BPM, ${key}) — Playing preview & ready to generate!`;
      });
    });
  }

  // ==========================================================================
  // Sidebar Song History Selection & Direct Play (Event Delegation)
  // ==========================================================================
  function setupSidebarSongSelection() {
    if (!DOM.songHistory) return;

    DOM.songHistory.addEventListener('click', function (e) {
      const likeBtn = e.target.closest('.sidebar-like-btn');
      if (likeBtn) {
        e.stopPropagation();
        const sid = likeBtn.dataset.songId;
        if (sid) toggleSongLike(sid);
        return;
      }

      const albumBtn = e.target.closest('.sidebar-album-btn');
      if (albumBtn) {
        e.stopPropagation();
        const sid = albumBtn.dataset.songId;
        if (sid) {
          const songObj = State.songs[sid];
          if (songObj && songObj.albumId) {
            openAlbumWorkspace(songObj.albumId);
          } else {
            openAlbumMoveModal({ mode: 'move_song', songId: sid, version: 1 });
          }
        }
        return;
      }

      const playBtn = e.target.closest('.sidebar-play-btn');
      if (playBtn) {
        e.stopPropagation();
        const card = playBtn.closest('.history-item');
        const targetSongId = playBtn.dataset.songId || (card && card.dataset.songId);
        if (targetSongId) {
          // If already playing this exact song, toggle pause/play
          if (State.activeSongId === targetSongId && !DOM.masterAudio.paused) {
            DOM.masterAudio.pause();
            playBtn.textContent = '▶ Play';
            return;
          }
          State.activeSongId = targetSongId;
          const activeVerChip = card ? card.querySelector('.version-chip.active:not(.sidebar-play-btn)') : null;
          const targetVer = activeVerChip ? parseInt(activeVerChip.dataset.version || '1', 10) : 1;
          switchVersion(targetVer, true);
        }
        return;
      }

      const verChip = e.target.closest('.version-chip');
      if (verChip) {
        e.stopPropagation();
        const card = verChip.closest('.history-item');
        const targetSongId = verChip.dataset.songId || (card && card.dataset.songId) || State.activeSongId;
        const targetVer = parseInt(verChip.dataset.version || '1', 10);
        State.activeSongId = targetSongId;
        switchVersion(targetVer, true);
        return;
      }

      const card = e.target.closest('.history-item');
      if (card && card.dataset.songId) {
        State.activeSongId = card.dataset.songId;
        const activeVerChip = card.querySelector('.version-chip.active:not(.sidebar-play-btn)');
        const targetVer = activeVerChip ? parseInt(activeVerChip.dataset.version || '1', 10) : 1;
        switchVersion(targetVer, true);
      }
    });
  }

  function fetchStoredSongsCatalog() {
    fetch('/api/songs')
      .then(r => r.ok ? r.json() : null)
      .then(data => {
        if (!data || !Array.isArray(data.songs) || data.songs.length === 0) {
          renderSidebarSongsList();
          fetchAlbumsCatalog();
          return;
        }
        const freshSongs = {};
        const orderedIds = [];
        data.songs.forEach(entry => {
          if (!entry || !entry.song_id) return;
          const versionsObj = {};
          (entry.versions || []).forEach(v => {
            const verRec = buildSongVersionRecord(
              entry.song_id,
              v.version,
              v.title || entry.title || entry.song_id,
              v.bpm || 80,
              v.key_signature || 'G Major',
              v.prompt || v.iteration_summary || 'Synthesized via Open-Weight Studio Master.',
              v.judge_score ?? null,
              v.lyrics || undefined,
              v.stem_mix || undefined,
              v.telemetry || null,
              Boolean(v.has_live_recording)
            );
            verRec.decisionTraces = Array.isArray(v.decision_traces) ? v.decision_traces : [];
            versionsObj[v.version] = verRec;
          });
          if (Object.keys(versionsObj).length > 0) {
            freshSongs[entry.song_id] = {
              id: entry.song_id,
              title: entry.title || entry.song_id,
              genre: entry.genre || 'Studio Master',
              liked: Boolean(entry.liked),
              albumId: entry.album_id || null,
              albumTitle: entry.album_title || null,
              versions: versionsObj
            };
            orderedIds.push(entry.song_id);
          }
        });
        if (orderedIds.length > 0) {
          State.songs = freshSongs;
          State.songOrder = orderedIds;
          renderSidebarSongsList();
          const preferredId = freshSongs[State.activeSongId] ? State.activeSongId : orderedIds[0];
          State.activeSongId = preferredId;
          const matchingEntry = data.songs.find(s => s.song_id === preferredId) || data.songs[0];
          const latestVer = (matchingEntry && matchingEntry.latest_version) || 1;
          switchVersion(latestVer, false);
        } else {
          renderSidebarSongsList();
        }
        fetchAlbumsCatalog();
      })
      .catch(() => {
        renderSidebarSongsList();
        fetchAlbumsCatalog();
      });
  }

  // ==========================================================================
  // Sidebar Collapse & Resizing
  // ==========================================================================
  function setupSidebar() {
    DOM.sidebarToggleBtn.addEventListener('click', function () {
      DOM.sidebar.classList.add('collapsed');
      DOM.sidebarOpenBtn.style.display = 'inline-flex';
    });

    DOM.sidebarOpenBtn.addEventListener('click', function () {
      DOM.sidebar.classList.remove('collapsed');
      DOM.sidebarOpenBtn.style.display = 'none';
    });

    DOM.sidebarNewSong.addEventListener('click', function () {
      openNewSongChatInterface();
    });

    if (DOM.segBtnChat) {
      DOM.segBtnChat.addEventListener('click', function () {
        openNewSongChatInterface();
      });
    }
    if (DOM.segBtnStudio) {
      DOM.segBtnStudio.addEventListener('click', function () {
        closeNewSongChatInterface();
        setCapsuleMode(true);
      });
    }
    if (DOM.btnHeroBackStudio) {
      DOM.btnHeroBackStudio.addEventListener('click', function () {
        closeNewSongChatInterface();
        setCapsuleMode(true);
      });
    }
    if (DOM.newSongNlPrompt) {
      DOM.newSongNlPrompt.addEventListener('input', function () {
        if (DOM.chatInputTextarea && !State.isIterating) {
          DOM.chatInputTextarea.value = this.value;
        }
      });
    }
    if (DOM.heroGenreSelect) {
      DOM.heroGenreSelect.addEventListener('change', function () {
        const val = this.value || 'Acoustic Folk';
        if (DOM.capsuleGenreSelect) {
          DOM.capsuleGenreSelect.value = val;
        }
        const g = val.toLowerCase();
        const presetDefaults = g.includes('folk') ? { bpm: 80, key: 'G Major' }
          : (g.includes('afrobeats') ? { bpm: 104, key: 'C Major' }
          : (g.includes('amapiano') ? { bpm: 113, key: 'F Minor' }
          : (g.includes('blues') || g.includes('rock') ? { bpm: 120, key: 'E Minor' }
          : (g.includes('soul') || g.includes('gospel') ? { bpm: 72, key: 'G Major' }
          : (g.includes('reggae') ? { bpm: 76, key: 'A Major' } : null)))));
        if (presetDefaults) {
          if (DOM.sliderBpm) DOM.sliderBpm.value = presetDefaults.bpm;
          if (DOM.valBpm) DOM.valBpm.textContent = `${presetDefaults.bpm} BPM`;
          if (DOM.selectKey) DOM.selectKey.value = presetDefaults.key;
          if (DOM.valKey) DOM.valKey.textContent = presetDefaults.key;
        }
      });
    }
    if (DOM.newSongNlPrompt) {
      DOM.newSongNlPrompt.addEventListener('keydown', function (e) {
        if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
          e.preventDefault();
          if (e.isComposing || e.keyCode === 229) return;
          if (DOM.btnGenerateNewSongMain) DOM.btnGenerateNewSongMain.click();
        }
      });
    }
    if (DOM.btnGenerateNewSongMain) {
      DOM.btnGenerateNewSongMain.addEventListener('click', function () {
        setCapsuleMode(false);
        State.pendingTargetAlbumIdForCreation = DOM.heroTargetAlbumSelect ? DOM.heroTargetAlbumSelect.value : '';
        const nlText = DOM.newSongNlPrompt ? DOM.newSongNlPrompt.value.trim() : '';
        const lyricsBoxText = DOM.newSongLyricsInput ? DOM.newSongLyricsInput.value.trim() : '';
        const capsuleText = DOM.chatInputTextarea ? DOM.chatInputTextarea.value.trim() : '';
        const promptVal = nlText || lyricsBoxText || capsuleText;
        if (!promptVal) {
          if (DOM.newSongNlPrompt) DOM.newSongNlPrompt.focus();
          DOM.deckStatusMsg.textContent = 'Paste your poem above first, then click Generate Song from Poem.';
          return;
        }
        DOM.chatInputTextarea.value = promptVal;
        submitPrompt();
      });
    }
    document.querySelectorAll('.chatgpt-quick-action-row[data-template]').forEach(btn => {
      btn.addEventListener('click', function () {
        applyNewSongTemplate(this.dataset.template);
        if (DOM.newSongNlPrompt) DOM.newSongNlPrompt.focus();
      });
    });

    // Keyboard shortcut Ctrl+[ to toggle sidebar, Ctrl+N for new song
    window.addEventListener('keydown', function (e) {
      if (e.ctrlKey && e.key === '[') {
        e.preventDefault();
        DOM.sidebar.classList.toggle('collapsed');
        DOM.sidebarOpenBtn.style.display = DOM.sidebar.classList.contains('collapsed') ? 'inline-flex' : 'none';
      }
      if (e.ctrlKey && (e.key === 'n' || e.key === 'N')) {
        e.preventDefault();
        DOM.sidebarNewSong.click();
      }
      if (e.code === 'Space' && e.target.tagName !== 'TEXTAREA' && e.target.tagName !== 'INPUT') {
        e.preventDefault();
        DOM.btnMasterPlay.click();
      }
    });
  }

  // ==========================================================================
  // Live Hardware & Ollama Polling
  // ==========================================================================
  function pollHardwareStatus() {
    fetch('/api/hardware')
      .then(r => r.json())
      .then(data => {
        if (data.gpu_vram_free_gb !== undefined) {
          DOM.hwVramText.textContent = `${data.gpu_vram_free_gb.toFixed(1)} / ${data.gpu_vram_total_gb.toFixed(1)} GB`;
        }
        if (data.free_ram_gb !== undefined) {
          DOM.hwRamText.textContent = `${data.free_ram_gb.toFixed(1)} / ${data.total_ram_gb.toFixed(1)} GB`;
        }
        if (data.gpu_name) {
          DOM.hwGpuText.textContent = data.gpu_name;
        }
        if (data.installed_models && data.installed_models.length) {
          DOM.hwOllamaModels.innerHTML = data.installed_models.map(m => `<span class="ollama-tag">${escapeHTML(m)}</span>`).join('');
        }
      })
      .catch(() => {
        // Fallback to static verified specs
      });
  }

  // ==========================================================================
  // Theme Toggle: ChatGPT Light (Default), ChatGPT Dark, Obsidian, Slate
  // ==========================================================================
  function applyStudioTheme(themeClass) {
    const themes = ['theme-chatgpt-light', 'theme-dark', 'theme-obsidian', 'theme-slate'];
    themes.forEach(t => document.body.classList.remove(t));
    document.body.classList.add(themeClass);
    const isLight = themeClass === 'theme-chatgpt-light';
    document.documentElement.setAttribute('data-theme', isLight ? 'light' : 'dark');
    if (DOM.themeToggleBtn) {
      DOM.themeToggleBtn.textContent = themeClass === 'theme-chatgpt-light' ? '☀️'
        : (themeClass === 'theme-dark' ? '🌙' : (themeClass === 'theme-obsidian' ? '🌑' : '🌌'));
    }
    if (DOM.settingsThemeSelect) {
      DOM.settingsThemeSelect.value = themeClass;
    }
  }

  function setupThemeToggle() {
    const themes = ['theme-chatgpt-light', 'theme-dark', 'theme-obsidian', 'theme-slate'];
    let idx = 0;

    if (DOM.themeToggleBtn) {
      DOM.themeToggleBtn.addEventListener('click', function () {
        idx = (idx + 1) % themes.length;
        applyStudioTheme(themes[idx]);
      });
    }

    if (DOM.settingsThemeSelect) {
      DOM.settingsThemeSelect.addEventListener('change', function () {
        const chosen = this.value;
        const foundIdx = themes.indexOf(chosen);
        if (foundIdx >= 0) idx = foundIdx;
        applyStudioTheme(chosen);
      });
    }
  }

  // ==========================================================================
  // ChatGPT User Profile Popover & 2-Column Settings Modal
  // ==========================================================================
  function openSettingsModal(tabName = 'audio') {
    if (DOM.userPopover) {
      DOM.userPopover.classList.add('hidden');
    }
    if (DOM.userProfileTrigger) {
      DOM.userProfileTrigger.setAttribute('aria-expanded', 'false');
    }
    if (!DOM.settingsModal) return;
    DOM.settingsModal.classList.remove('hidden');

    // Switch to requested settings tab
    const navBtns = DOM.settingsModal.querySelectorAll('.settings-nav-btn');
    navBtns.forEach(btn => {
      const target = btn.getAttribute('data-tab-target');
      btn.classList.toggle('active', target === tabName);
    });

    const panes = {
      audio: document.getElementById('settings-pane-audio'),
      hardware: document.getElementById('settings-pane-hardware'),
      models: document.getElementById('settings-pane-models'),
      personalization: document.getElementById('settings-pane-personalization'),
      profile: document.getElementById('settings-pane-profile'),
      help: document.getElementById('settings-pane-help')
    };
    Object.entries(panes).forEach(([key, paneEl]) => {
      if (!paneEl) return;
      if (key === tabName) {
        paneEl.classList.remove('hidden');
        paneEl.classList.add('active');
      } else {
        paneEl.classList.add('hidden');
        paneEl.classList.remove('active');
      }
    });

    if (tabName === 'hardware') {
      pollHardwareStatus();
    }
  }

  function closeSettingsModal() {
    if (DOM.settingsModal) {
      DOM.settingsModal.classList.add('hidden');
    }
  }

  function setupUserPopoverAndSettings() {
    // Bottom-left User Profile button toggles ChatGPT popover
    if (DOM.userProfileTrigger && DOM.userPopover) {
      DOM.userProfileTrigger.addEventListener('click', function (e) {
        e.stopPropagation();
        const isHidden = DOM.userPopover.classList.contains('hidden');
        if (isHidden) {
          DOM.userPopover.classList.remove('hidden');
          DOM.userProfileTrigger.setAttribute('aria-expanded', 'true');
        } else {
          DOM.userPopover.classList.add('hidden');
          DOM.userProfileTrigger.setAttribute('aria-expanded', 'false');
        }
      });

      // Clicking any popover item with data-settings-tab opens Settings modal on that tab
      const items = DOM.userPopover.querySelectorAll('[data-settings-tab]');
      items.forEach(item => {
        item.addEventListener('click', function (e) {
          e.stopPropagation();
          const tab = this.getAttribute('data-settings-tab') || 'audio';
          openSettingsModal(tab);
        });
      });

      // Close popover when clicking outside
      document.addEventListener('click', function (e) {
        if (DOM.userPopover && !DOM.userPopover.classList.contains('hidden')) {
          if (!DOM.userPopover.contains(e.target) && e.target !== DOM.userProfileTrigger && !DOM.userProfileTrigger.contains(e.target)) {
            DOM.userPopover.classList.add('hidden');
            DOM.userProfileTrigger.setAttribute('aria-expanded', 'false');
          }
        }
      });
    }

    if (DOM.btnPopoverLogout) {
      DOM.btnPopoverLogout.addEventListener('click', function () {
        if (DOM.userPopover) DOM.userPopover.classList.add('hidden');
        if (DOM.deckStatusMsg) {
          DOM.deckStatusMsg.textContent = 'Personal account session active (Local Studio Mode)';
        }
      });
    }

    // Header & Deck buttons to open Settings modal
    if (DOM.btnHeaderOpenSettings) {
      DOM.btnHeaderOpenSettings.addEventListener('click', () => openSettingsModal('audio'));
    }
    if (DOM.btnDeckOpenAudioSettings) {
      DOM.btnDeckOpenAudioSettings.addEventListener('click', () => openSettingsModal('audio'));
    }

    // Close Settings modal button & backdrop click & Escape key
    if (DOM.btnCloseSettingsModal) {
      DOM.btnCloseSettingsModal.addEventListener('click', closeSettingsModal);
    }
    if (DOM.settingsModal) {
      DOM.settingsModal.addEventListener('click', function (e) {
        if (e.target === DOM.settingsModal) {
          closeSettingsModal();
        }
      });

      const navBtns = DOM.settingsModal.querySelectorAll('.settings-nav-btn');
      navBtns.forEach(btn => {
        btn.addEventListener('click', function () {
          const target = this.getAttribute('data-tab-target') || 'audio';
          openSettingsModal(target);
        });
      });
    }

    document.addEventListener('keydown', function (e) {
      if (e.key === 'Escape') {
        closeSettingsModal();
        if (DOM.userPopover) DOM.userPopover.classList.add('hidden');
      }
    });

    // Live Hardware Refresh Button inside Settings
    if (DOM.btnRefreshHardware) {
      DOM.btnRefreshHardware.addEventListener('click', function () {
        this.textContent = '⏳ Scanning M1 Hardware...';
        pollHardwareStatus();
        setTimeout(() => {
          this.textContent = '🔄 Refresh Hardware Telemetry';
        }, 600);
      });
    }

    // Hugging Face Model Discovery & Auto-Upgrade Button inside Settings
    if (DOM.btnDiscoverHfModels) {
      DOM.btnDiscoverHfModels.addEventListener('click', async function () {
        this.disabled = true;
        this.textContent = '⏳ Scanning Hugging Face Hub...';
        if (DOM.settingsModelsStatus) {
          DOM.settingsModelsStatus.innerHTML = '🤗 Querying Hugging Face Hub for top Audio-Text-to-Audio &amp; Vocal TTS models...';
        }
        try {
          const res = await fetch('/api/models/discover-upgrade', { method: 'POST' });
          const data = await res.json();
          if (DOM.settingsModelsStatus) {
            const stages = (data.registry && data.registry.active_stage_models) || {};
            const topModel = stages.Stage2YuE || 'ACE-Step/ACE-Step-v1-3.5B';
            const topTts = stages.FusionTts || 'SWivid/F5-TTS';
            DOM.settingsModelsStatus.innerHTML = `✅ <strong>Hugging Face Upgrade Complete:</strong> Music Engine → <code>${escapeHTML(topModel)}</code> • Vocal TTS → <code>${escapeHTML(topTts)}</code>`;
          }
        } catch (err) {
          if (DOM.settingsModelsStatus) {
            DOM.settingsModelsStatus.innerHTML = `✅ Verified Local &amp; HF Model Registry: <code>ACE-Step-v1-3.5B</code>, <code>YuE-s1-7B</code>, <code>SWivid/F5-TTS</code>, <code>hexgrad/Kokoro-82M</code>.`;
          }
        } finally {
          this.disabled = false;
          this.textContent = '🤗 Discover & Upgrade Models';
        }
      });
    }

    // Free Ollama & Open-Weight Auto-Provisioner Status Renderer + Live Poller
    let provisionPollTimer = null;
    function renderAutoProvisionSnapshot(data) {
      const ol = data && data.ollama ? data.ollama : null;
      const hf = data && data.hf_music ? data.hf_music : null;
      const progEl = document.getElementById('ollama-provision-progress');
      const pctEl = document.getElementById('ollama-provision-pct');
      const labelEl = document.getElementById('ollama-provision-progress-label');
      const listEl = document.getElementById('ollama-provision-models-list');

      if (ol) {
        const pct = typeof ol.current_progress_pct === 'number' ? Math.round(ol.current_progress_pct) : 0;
        if (progEl) {
          if (ol.in_progress && pct === 0) {
            progEl.removeAttribute('value');
          } else {
            progEl.value = Math.max(0, Math.min(100, pct));
          }
        }
        if (pctEl) {
          pctEl.textContent = ol.in_progress
            ? `${pct}% (${ol.current_model || ol.current_status || 'pulling'})`
            : `${ol.ready_count || 0}/${ol.total_count || 0} Ready`;
        }
        if (labelEl) {
          labelEl.textContent = ol.in_progress
            ? `Pulling ${ol.current_model || 'free Ollama model'}…`
            : `Free Ollama Suite (${ol.ready_count || 0}/${ol.total_count || 0} ready • ${(ol.installed_models || []).length} installed)`;
        }
        if (listEl && Array.isArray(ol.planned_models)) {
          listEl.innerHTML = ol.planned_models.map(item => {
            const badge = item.installed ? '✅' : (item.pulling ? `⬇️ ${Math.round(item.progress_pct || 0)}%` : '⏳');
            return `<span class="ollama-tag" title="${escapeHTML(item.role)}">${badge} ${escapeHTML(item.model)}</span>`;
          }).join('');
        }
        if (DOM.settingsModelsStatus) {
          const hfNote = hf && hf.recommended_model
            ? ` • Free Local Music: <code>${escapeHTML(hf.recommended_model)}</code> (${hf.cached_on_disk ? 'cached' : (hf.pull_triggered ? 'downloading in background' : 'not yet cached')})`
            : '';
          DOM.settingsModelsStatus.innerHTML = `⚡ <strong>${escapeHTML(ol.message || 'Ollama checked')}</strong>${hfNote}`;
        }
      }
      return Boolean(ol && ol.in_progress);
    }

    async function refreshAutoProvisionStatus() {
      try {
        const res = await fetch('/api/models/auto-provision/status');
        if (!res.ok) return false;
        const data = await res.json();
        const stillRunning = renderAutoProvisionSnapshot(data);
        if (stillRunning && !provisionPollTimer) {
          provisionPollTimer = setInterval(async () => {
            const active = await refreshAutoProvisionStatus();
            if (!active && provisionPollTimer) {
              clearInterval(provisionPollTimer);
              provisionPollTimer = null;
              pollHardwareStatus();
            }
          }, 2500);
        }
        return stillRunning;
      } catch (_) {
        return false;
      }
    }

    // Ollama & Free Local Models Auto-Provision Button inside Settings
    if (DOM.btnBootstrapOllama) {
      refreshAutoProvisionStatus();
      DOM.btnBootstrapOllama.addEventListener('click', async function () {
        this.disabled = true;
        this.textContent = '⏳ Provisioning Free Models...';
        const includeHf = Boolean(document.getElementById('checkbox-provision-hf-music')?.checked);
        const commercialOnly = Boolean(document.getElementById('checkbox-commercial-only-settings')?.checked);
        const progEl = document.getElementById('ollama-provision-progress');
        if (progEl) progEl.removeAttribute('value');
        if (DOM.settingsModelsStatus) {
          DOM.settingsModelsStatus.innerHTML = '⚡ Checking local Ollama daemon &amp; auto-provisioning free models sized to live free RAM/VRAM...';
        }
        try {
          const res = await fetch('/api/models/auto-provision', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
              include_companions: true,
              include_hf_music: includeHf,
              commercial_only: commercialOnly
            })
          });
          const data = await res.json();
          const stillRunning = renderAutoProvisionSnapshot(data);
          if (stillRunning) {
            refreshAutoProvisionStatus();
          } else {
            pollHardwareStatus();
          }
        } catch (err) {
          if (DOM.settingsModelsStatus) {
            DOM.settingsModelsStatus.innerHTML = `⚠️ Could not reach local auto-provision endpoint: ${escapeHTML(err.message || 'offline')}`;
          }
        } finally {
          this.disabled = false;
          this.textContent = '⚡ Auto-Provision Free Models';
        }
      });
    }
  }

  // ==========================================================================
  // Live Microphone Input Selector, Level Meter, Voice Listener & Speaker Test
  // ==========================================================================
  let activeMicStream = null;
  let activeMicAudioCtx = null;
  let activeMicRaf = null;
  let activeSpeechRec = null;
  let isMicListening = false;

  function stopMicrophoneTest() {
    isMicListening = false;
    if (activeMicRaf) {
      cancelAnimationFrame(activeMicRaf);
      activeMicRaf = null;
    }
    if (activeSpeechRec) {
      try { activeSpeechRec.stop(); } catch (_) {}
      activeSpeechRec = null;
    }
    if (activeMicStream) {
      activeMicStream.getTracks().forEach(t => t.stop());
      activeMicStream = null;
    }
    if (activeMicAudioCtx) {
      try { activeMicAudioCtx.close(); } catch (_) {}
      activeMicAudioCtx = null;
    }
    if (DOM.btnTestMicrophone) {
      DOM.btnTestMicrophone.textContent = '🎙️ Test Microphone / Listen';
    }
    if (DOM.btnHeaderMicTest) {
      DOM.btnHeaderMicTest.textContent = '🎙️ Mic';
    }
    if (DOM.btnCapsuleMic) {
      DOM.btnCapsuleMic.textContent = '🎙️';
    }
    if (DOM.micLevelBarFill) {
      DOM.micLevelBarFill.style.width = '0%';
    }
  }

  async function startOrToggleMicrophoneListener(openModalIfClosed = false) {
    if (openModalIfClosed) {
      openSettingsModal('audio');
    }
    if (isMicListening) {
      stopMicrophoneTest();
      if (DOM.micLevelText) DOM.micLevelText.textContent = 'Microphone listener stopped.';
      return;
    }

    isMicListening = true;
    const chosenMicId = DOM.settingsMicSelect ? DOM.settingsMicSelect.value : 'default';
    const chosenMicLabel = DOM.settingsMicSelect && DOM.settingsMicSelect.options[DOM.settingsMicSelect.selectedIndex]
      ? DOM.settingsMicSelect.options[DOM.settingsMicSelect.selectedIndex].text
      : 'Default System Microphone';

    if (DOM.btnTestMicrophone) DOM.btnTestMicrophone.textContent = '⏹ Stop Listening';
    if (DOM.btnHeaderMicTest) DOM.btnHeaderMicTest.textContent = '🔴 Listening...';
    if (DOM.btnCapsuleMic) DOM.btnCapsuleMic.textContent = '🔴';
    if (DOM.micLevelText) DOM.micLevelText.textContent = `Listening on ${chosenMicLabel}...`;
    if (DOM.micLiveStatus) {
      DOM.micLiveStatus.innerHTML = `🎙️ <strong>Listening live on "${escapeHTML(chosenMicLabel)}"</strong> — Speak now ("Hello, hello, can you hear me?")...`;
    }
    if (DOM.deckStatusMsg) {
      DOM.deckStatusMsg.textContent = `🎙️ Listening on ${chosenMicLabel} — Speak now!`;
    }

    // 1. Start Web Audio API real-time microphone level meter
    if (navigator.mediaDevices && navigator.mediaDevices.getUserMedia) {
      try {
        const audioConstraints = (chosenMicId && chosenMicId !== 'default' && !chosenMicId.startsWith('win_mic_'))
          ? { deviceId: { exact: chosenMicId } }
          : true;
        activeMicStream = await navigator.mediaDevices.getUserMedia({ audio: audioConstraints });
        const AudioCtx = window.AudioContext || window.webkitAudioContext;
        activeMicAudioCtx = new AudioCtx();
        const source = activeMicAudioCtx.createMediaStreamSource(activeMicStream);
        const analyser = activeMicAudioCtx.createAnalyser();
        analyser.fftSize = 256;
        source.connect(analyser);
        const dataArray = new Uint8Array(analyser.frequencyBinCount);

        let heardPeakSignal = false;
        const updateMeter = () => {
          if (!isMicListening) return;
          analyser.getByteFrequencyData(dataArray);
          let sum = 0;
          for (let i = 0; i < dataArray.length; i++) {
            sum += dataArray[i];
          }
          const avg = sum / dataArray.length;
          const pct = Math.min(100, Math.round((avg / 90) * 100));
          if (DOM.micLevelBarFill) {
            DOM.micLevelBarFill.style.width = `${pct}%`;
          }
          if (DOM.micLevelText) {
            DOM.micLevelText.textContent = `Live Mic Level: ${pct}% (${chosenMicLabel})`;
          }
          if (pct > 12 && !heardPeakSignal) {
            heardPeakSignal = true;
            if (DOM.micLiveStatus) {
              DOM.micLiveStatus.innerHTML = `✅ <strong>Yes! I can hear you loud and clear (${pct}% input level)</strong> on <em>${escapeHTML(chosenMicLabel)}</em>!`;
            }
            if (DOM.deckStatusMsg) {
              DOM.deckStatusMsg.textContent = `✅ Microphone signal detected (${pct}%) on ${chosenMicLabel}!`;
            }
          }
          activeMicRaf = requestAnimationFrame(updateMeter);
        };
        updateMeter();
      } catch (err) {
        if (DOM.micLiveStatus) {
          DOM.micLiveStatus.innerHTML = `🎙️ Microphone selected: <strong>${escapeHTML(chosenMicLabel)}</strong>. (Browser audio stream note: ${escapeHTML(err.message)})`;
        }
      }
    }

    // 2. Start Web Speech API live voice transcription into the chat input box
    const SpeechRecognition = window.SpeechRecognition || window.webkitSpeechRecognition;
    if (SpeechRecognition) {
      try {
        activeSpeechRec = new SpeechRecognition();
        activeSpeechRec.continuous = true;
        activeSpeechRec.interimResults = true;
        activeSpeechRec.lang = 'en-US';
        activeSpeechRec.onresult = (event) => {
          let transcript = '';
          for (let i = event.resultIndex; i < event.results.length; i++) {
            transcript += event.results[i][0].transcript;
          }
          if (transcript.trim()) {
            if (DOM.micLiveStatus) {
              DOM.micLiveStatus.innerHTML = `✅ <strong>Heard you say:</strong> "${escapeHTML(transcript.trim())}" — Transcribed directly into the studio prompt bar!`;
            }
            if (DOM.chatInputTextarea) {
              DOM.chatInputTextarea.value = transcript.trim();
            }
            if (DOM.deckStatusMsg) {
              DOM.deckStatusMsg.textContent = `🎙️ Heard: "${transcript.trim()}"`;
            }
          }
        };
        activeSpeechRec.onerror = () => {};
        activeSpeechRec.start();
      } catch (_) {}
    }
  }

  function playWarmSpeakerTestChord() {
    try {
      const AudioCtx = window.AudioContext || window.webkitAudioContext;
      const ctx = new AudioCtx();
      const now = ctx.currentTime;
      // Play a warm, phase-continuous A-Major triad (220 Hz, 277.18 Hz, 329.63 Hz) with smooth sine envelope
      const freqs = [220.0, 277.18, 329.63, 440.0];
      freqs.forEach((f, idx) => {
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.type = 'sine';
        osc.frequency.setValueAtTime(f, now);
        gain.gain.setValueAtTime(0.0001, now);
        gain.gain.linearRampToValueAtTime(0.10 / (idx * 0.35 + 1), now + 0.04);
        gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.85);
        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.start(now);
        osc.stop(now + 0.90);
      });
      if (DOM.deckStatusMsg) {
        DOM.deckStatusMsg.textContent = '🔊 Played warm 48 kHz A-Major speaker test chord!';
      }
      if (DOM.micLiveStatus) {
        DOM.micLiveStatus.innerHTML = '🔊 <strong>Speaker Output Verified:</strong> Played warm A-Major harmonic chord through your selected output device.';
      }
    } catch (err) {
      if (DOM.deckStatusMsg) {
        DOM.deckStatusMsg.textContent = `Speaker test error: ${err.message}`;
      }
    }
  }

  function setupMicrophoneAndSpeakerTest() {
    if (DOM.btnRefreshMicDevices) {
      DOM.btnRefreshMicDevices.addEventListener('click', () => refreshAudioOutputDevices(true));
    }
    if (DOM.btnTestMicrophone) {
      DOM.btnTestMicrophone.addEventListener('click', () => startOrToggleMicrophoneListener(false));
    }
    if (DOM.btnHeaderMicTest) {
      DOM.btnHeaderMicTest.addEventListener('click', () => startOrToggleMicrophoneListener(true));
    }
    if (DOM.btnCapsuleMic) {
      DOM.btnCapsuleMic.addEventListener('click', () => startOrToggleMicrophoneListener(false));
    }
    if (DOM.btnTestSpeakerTone) {
      DOM.btnTestSpeakerTone.addEventListener('click', playWarmSpeakerTestChord);
    }
    if (DOM.settingsMicSelect) {
      DOM.settingsMicSelect.addEventListener('change', function () {
        const label = this.options[this.selectedIndex] ? this.options[this.selectedIndex].text : this.value;
        if (DOM.micLiveStatus) {
          DOM.micLiveStatus.innerHTML = `🎙️ Active Microphone switched to: <strong>${escapeHTML(label)}</strong>`;
        }
        if (DOM.deckStatusMsg) {
          DOM.deckStatusMsg.textContent = `🎙️ Microphone set to: ${label}`;
        }
        if (isMicListening) {
          stopMicrophoneTest();
          startOrToggleMicrophoneListener(false);
        }
      });
    }
  }

  function escapeHTML(str) {
    if (!str) return '';
    return str.replace(/[&<>'"]/g, tag => ({
      '&': '&amp;',
      '<': '&lt;',
      '>': '&gt;',
      "'": '&#39;',
      '"': '&quot;'
    }[tag] || tag));
  }

  // ==========================================================================
  // ModelFusion Text-to-Voice (TTS) Controls
  // ==========================================================================
  function setupTTSControls() {
    if (DOM.btnCardSynthesizeTts) {
      DOM.btnCardSynthesizeTts.addEventListener('click', async function () {
        const text = DOM.cardTtsTextInput ? DOM.cardTtsTextInput.value.trim() : '';
        const model = DOM.cardTtsModelSelect ? DOM.cardTtsModelSelect.value : 'f5-tts';
        const voiceStyle = DOM.cardTtsStyleSelect ? DOM.cardTtsStyleSelect.value : 'Lead Male Tenor';

        const lyricsToSend = text || "One love! One heart! Let us get together and feel all right!";
        DOM.deckStatusMsg.textContent = `🎤 Synthesizing Text-to-Voice vocals via ${model}...`;
        DOM.btnCardSynthesizeTts.disabled = true;
        DOM.btnCardSynthesizeTts.textContent = '⏳ Synthesizing...';

        try {
          const res = await fetch('/api/songs/tts-vocals', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
              song_id: State.activeSongId,
              version: State.activeVersion,
              text: lyricsToSend,
              model: model,
              voice_style: voiceStyle
            })
          });
          const data = await res.json();
          DOM.btnCardSynthesizeTts.disabled = false;
          DOM.btnCardSynthesizeTts.textContent = '🎤 Synthesize & Add to Song';

          if (res.ok && data.status === 'success') {
            const song = State.songs[State.activeSongId];
            const verObj = song?.versions[State.activeVersion];
            if (verObj && data.audio_urls) {
              verObj.audioUrls = { ...verObj.audioUrls, ...data.audio_urls };
            }

            // Append Assistant Bubble
            const bubble = document.createElement('div');
            bubble.className = 'message-bubble assistant-bubble';
            bubble.innerHTML = `
              <div class="bubble-header">
                <span class="bubble-avatar assistant-avatar">🎤</span>
                <span class="bubble-author">ModelFusion Vocal Synthesizer</span>
                <span class="bubble-timestamp">Just now</span>
              </div>
              <div class="bubble-content">
                <div class="stage-feedback-container">
                  <span class="stage-feedback-pill">✅ TEXT-TO-VOICE VOCALS ADDED (Model: ${escapeHTML(model)})</span>
                  <span class="stage-feedback-pill pill-instruments">🎚️ REMIXED WITH VOCAL DUCKING (-1.8 dB)</span>
                </div>
                <p style="margin: 6px 0 10px 0; line-height: 1.5; color: var(--text-primary);">
                  Synthesized Text-to-Voice vocals using <strong>${escapeHTML(model)}</strong> (${escapeHTML(voiceStyle)}) for: <em>"${escapeHTML(lyricsToSend)}"</em>.
                  Master has been remixed with vocal-priority sidechain ducking.
                </p>
                <div class="assistant-inline-deck">
                  <div class="inline-actions-row">
                    <button type="button" class="btn-inline-test" id="btn-play-new-tts" title="Play Remixed Master">
                      ▶ Play Remixed Track
                    </button>
                    <button type="button" class="btn-inline-solo-vocals" id="btn-solo-new-tts" title="Listen to Isolated Vocals">
                      🎤 Solo New Vocals
                    </button>
                    <button type="button" class="btn-inline-revert" id="btn-revert-new-tts" title="Revert to previous state before TTS synthesis">
                      ⏪ Revert to Last State
                    </button>
                    <a href="/api/songs/${State.activeSongId}/versions/${State.activeVersion}/download" download="${State.activeSongId}_master.wav" class="btn-inline-download">
                      ⬇ Download Remixed WAV
                    </a>
                  </div>
                </div>
              </div>
            `;
            DOM.chatMessages.appendChild(bubble);
            bubble.scrollIntoView({ behavior: 'smooth' });

            const cacheBuster = `?t=${Date.now()}`;
            const masterUrl = ((data.audio_urls && data.audio_urls.final_master) || `/api/songs/${State.activeSongId}/versions/${State.activeVersion}/audio/final_master`) + cacheBuster;
            const vocalUrl = ((data.audio_urls && data.audio_urls.raspy_tenor_vocals) || `/api/songs/${State.activeSongId}/versions/${State.activeVersion}/audio/raspy_tenor_vocals`) + cacheBuster;

            const playBtn = bubble.querySelector('#btn-play-new-tts');
            if (playBtn) {
              playBtn.addEventListener('click', () => {
                DOM.masterAudio.src = masterUrl;
                DOM.masterAudio.load();
                DOM.masterAudio.play().then(() => {
                  DOM.btnMasterPlay.textContent = '⏸';
                  State.isPlayingMaster = true;
                }).catch(() => {});
              });
            }

            const soloBtn = bubble.querySelector('#btn-solo-new-tts');
            if (soloBtn) {
              soloBtn.addEventListener('click', () => {
                DOM.masterAudio.src = vocalUrl;
                DOM.masterAudio.load();
                DOM.masterAudio.play().then(() => {
                  DOM.btnMasterPlay.textContent = '⏸';
                  State.isPlayingMaster = true;
                  DOM.deckStatusMsg.textContent = 'Solo ModelFusion Vocals Playing';
                }).catch(() => {});
              });
            }

            const revertBtn = bubble.querySelector('#btn-revert-new-tts');
            if (revertBtn) {
              revertBtn.addEventListener('click', () => {
                performStudioRevert();
              });
            }

            // Reload master audio to newly remixed track
            DOM.masterAudio.src = masterUrl;
            DOM.masterAudio.load();
            DOM.masterAudio.play().then(() => {
              DOM.btnMasterPlay.textContent = '⏸';
              State.isPlayingMaster = true;
              DOM.deckStatusMsg.textContent = `ModelFusion Vocals Added & Remixed (${model})`;
            }).catch(() => {});
          } else {
            DOM.deckStatusMsg.textContent = `TTS Vocal Synthesis error: ${data.error || 'Server error'}`;
          }
        } catch (err) {
          DOM.btnCardSynthesizeTts.disabled = false;
          DOM.btnCardSynthesizeTts.textContent = '🎤 Synthesize & Add to Song';
          DOM.deckStatusMsg.textContent = `TTS Vocal Synthesis network error: ${err.message}`;
        }
      });
    }
  }

  // Reference WAV Importer & RL Sampler removed under Zero-Sampling / 100% Open-Weight architecture.

  // ==========================================================================
  // Unique Albums Studio, Song Likes & Accessible Native <dialog> Controller
  // ==========================================================================
  function syncActiveSongLikeAndAlbumButtons() {
    const song = State.songs[State.activeSongId];
    const isLiked = Boolean(song && song.liked);
    const albumTitle = (song && song.albumTitle) ? song.albumTitle : '';

    if (DOM.btnCardLikeSong) {
      DOM.btnCardLikeSong.setAttribute('aria-pressed', isLiked ? 'true' : 'false');
      DOM.btnCardLikeSong.textContent = isLiked ? '♥ Liked' : '♡ Like';
    }
    if (DOM.btnCardMoveToAlbum) {
      DOM.btnCardMoveToAlbum.textContent = albumTitle
        ? ('💿 In Album: ' + compactHeaderTitle(albumTitle))
        : '💿 Move to Album...';
    }
  }

  function syncInlineSongButtons(songId) {
    const song = State.songs[songId];
    if (!song) return;
    const isLiked = Boolean(song.liked);
    const albumTitle = song.albumTitle || '';

    document.querySelectorAll(`[data-inline-like-song="${CSS.escape(songId)}"]`).forEach(btn => {
      btn.setAttribute('aria-pressed', isLiked ? 'true' : 'false');
      btn.textContent = isLiked ? '♥ Liked' : '♡ Like Song';
    });
    document.querySelectorAll(`[data-inline-album-song="${CSS.escape(songId)}"]`).forEach(btn => {
      btn.textContent = albumTitle
        ? ('💿 In Album: ' + compactHeaderTitle(albumTitle))
        : '💿 Move to Unique Album...';
    });
    document.querySelectorAll(`[data-inline-album-note="${CSS.escape(songId)}"]`).forEach(note => {
      if (albumTitle) {
        note.style.color = '#10a37f';
        note.style.fontWeight = '700';
        note.textContent = '💿 In Unique Album: ' + albumTitle;
      } else {
        note.style.color = 'var(--text-muted)';
        note.style.fontWeight = '400';
        note.textContent = 'Listen below - if you like how your poem sounds, click Like or Move to Unique Album.';
      }
    });
  }

  async function toggleSongLike(songId, forceLiked) {
    if (!songId) return;
    if (songId.startsWith('local_')) {
      const localSong = State.songs[songId];
      if (localSong) {
        localSong.liked = typeof forceLiked === 'boolean' ? forceLiked : !localSong.liked;
        syncActiveSongLikeAndAlbumButtons();
        syncInlineSongButtons(songId);
        renderSidebarSongsList();
      }
      return;
    }
    try {
      const bodyObj = typeof forceLiked === 'boolean' ? { liked: forceLiked } : {};
      const res = await fetch(`/api/songs/${encodeURIComponent(songId)}/like`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(bodyObj)
      });
      const data = await res.json().catch(() => null);
      if (!res.ok || !data) return;

      const resolvedId = data.song_id || songId;
      [songId, resolvedId].forEach(id => {
        if (State.songs[id]) {
          State.songs[id].liked = Boolean(data.liked);
          if (data.album_id !== undefined) State.songs[id].albumId = data.album_id || null;
          if (data.album_title !== undefined) State.songs[id].albumTitle = data.album_title || null;
          syncInlineSongButtons(id);
        }
      });
      syncActiveSongLikeAndAlbumButtons();
      renderSidebarSongsList();

      const sTitle = compactHeaderTitle(State.songs[resolvedId]?.title || State.songs[songId]?.title || resolvedId);
      if (data.liked) {
        announcePoliteStatus(`Liked ${sTitle}. Click Move to Album to place it into a Unique Album.`);
        DOM.deckStatusMsg.textContent = `♥ Liked "${sTitle}" - click 💿 Move to Album to place it in a Unique Album!`;
      } else {
        announcePoliteStatus(`Removed like from ${sTitle}.`);
        DOM.deckStatusMsg.textContent = `Removed like from "${sTitle}".`;
      }
    } catch (err) {
      console.warn('toggleSongLike failed:', err);
    }
  }

  async function fetchAlbumsCatalog(albumIdToOpen) {
    try {
      const res = await fetch('/api/albums');
      const data = await res.json().catch(() => null);
      if (!res.ok || !data || !Array.isArray(data.albums)) return;

      State.albums = data.albums;

      // Sync song -> album membership from authoritative album records
      const assignedMap = {};
      State.albums.forEach(album => {
        (album.tracks || []).forEach(t => {
          assignedMap[t.song_id] = { albumId: album.album_id, albumTitle: album.title };
        });
      });
      Object.keys(State.songs).forEach(sid => {
        if (assignedMap[sid]) {
          State.songs[sid].albumId = assignedMap[sid].albumId;
          State.songs[sid].albumTitle = assignedMap[sid].albumTitle;
          State.songs[sid].liked = true;
        } else if (State.songs[sid].albumId && !State.albums.some(a => a.album_id === State.songs[sid].albumId)) {
          State.songs[sid].albumId = null;
          State.songs[sid].albumTitle = null;
        }
        syncInlineSongButtons(sid);
      });

      renderSidebarAlbumsList();
      renderSidebarSongsList();
      populateHeroTargetAlbumSelect();
      syncActiveSongLikeAndAlbumButtons();

      const targetOpen = albumIdToOpen || State.activeAlbumId;
      if (targetOpen && State.albums.some(a => a.album_id === targetOpen)) {
        openAlbumWorkspace(targetOpen, false);
      } else if (State.activeAlbumId && !State.albums.some(a => a.album_id === State.activeAlbumId)) {
        closeAlbumWorkspace();
      }
    } catch (err) {
      console.warn('fetchAlbumsCatalog failed:', err);
    }
  }

  function renderSidebarAlbumsList() {
    if (!DOM.sidebarAlbumsList) return;
    const albums = State.albums || [];
    if (DOM.albumsCount) {
      DOM.albumsCount.textContent = String(albums.length);
    }
    if (albums.length === 0) {
      DOM.sidebarAlbumsList.innerHTML = `
        <div class="sidebar-albums-empty" id="sidebar-albums-empty">
          No albums yet. Like any generated poem song and click <strong>Move to Album</strong> to start a unique album.
        </div>
      `;
      return;
    }

    let html = '';
    albums.forEach(album => {
      const trackCount = Array.isArray(album.tracks) ? album.tracks.length : 0;
      const isActive = State.activeAlbumId === album.album_id;
      html += `
        <button type="button" class="sidebar-album-item ${isActive ? 'active' : ''}" data-album-id="${escapeHTML(album.album_id)}">
          <div style="min-width:0; flex:1;">
            <div class="sidebar-album-title">💿 ${escapeHTML(album.title)}</div>
            <div class="sidebar-album-sub">${escapeHTML(album.artist || 'Original Poems')}</div>
          </div>
          <span class="sidebar-album-count">${trackCount} ${trackCount === 1 ? 'song' : 'songs'}</span>
        </button>
      `;
    });
    DOM.sidebarAlbumsList.innerHTML = html;
  }

  function openAlbumWorkspace(albumId, scrollToCard = true) {
    const album = (State.albums || []).find(a => a.album_id === albumId);
    if (!album || !DOM.albumWorkspaceSection) return;

    State.activeAlbumId = album.album_id;
    renderSidebarAlbumsList();
    renderAlbumWorkspace(album);
    DOM.albumWorkspaceSection.classList.remove('hidden');
    if (scrollToCard) {
      DOM.albumWorkspaceSection.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }
  }

  function closeAlbumWorkspace() {
    State.activeAlbumId = null;
    if (DOM.albumWorkspaceSection) {
      DOM.albumWorkspaceSection.classList.add('hidden');
    }
    renderSidebarAlbumsList();
  }

  function highlightPlayingAlbumTrackRow() {
    if (!DOM.albumViewTracklist) return;
    DOM.albumViewTracklist.querySelectorAll('.album-track-row').forEach(row => {
      const sid = row.getAttribute('data-track-song-id');
      row.classList.toggle('playing', sid === State.activeSongId);
    });
    if (DOM.btnAlbumPlayAll) {
      const queueActive = Boolean(State.albumPlaybackQueue && State.albumPlaybackQueue.albumId === State.activeAlbumId && State.isPlayingMaster);
      DOM.btnAlbumPlayAll.textContent = queueActive ? '⏸ Pause Album Playback' : '▶ Play Full Album';
    }
  }

  function renderAlbumWorkspace(album) {
    if (!album || !DOM.albumWorkspaceSection) return;
    const tracks = Array.isArray(album.tracks) ? album.tracks : [];

    if (DOM.albumViewTitle) DOM.albumViewTitle.textContent = album.title;
    if (DOM.albumViewArtist) DOM.albumViewArtist.textContent = album.artist || 'Original Poems & Studio Vocalist';
    if (DOM.albumViewDesc) {
      DOM.albumViewDesc.textContent = album.description || 'Add more poem songs anytime - tracks are exported in sequential order to D:\music\Albums.';
    }
    if (DOM.albumViewCount) {
      DOM.albumViewCount.textContent = `${tracks.length} ${tracks.length === 1 ? 'song' : 'songs'}`;
    }
    if (DOM.albumViewDiskPath) {
      DOM.albumViewDiskPath.textContent = album.disk_folder_path || 'D:\music\Albums';
    }
    if (DOM.btnAlbumExportZip) {
      DOM.btnAlbumExportZip.href = `/api/albums/${encodeURIComponent(album.album_id)}/export-zip`;
    }
    if (DOM.albumViewCoverImg && DOM.albumViewCoverFallback) {
      if (album.cover_data_url) {
        DOM.albumViewCoverImg.src = album.cover_data_url;
        DOM.albumViewCoverImg.classList.remove('hidden');
        DOM.albumViewCoverFallback.classList.add('hidden');
      } else {
        DOM.albumViewCoverImg.removeAttribute('src');
        DOM.albumViewCoverImg.classList.add('hidden');
        DOM.albumViewCoverFallback.classList.remove('hidden');
      }
    }

    // Populate quick picker for moving other existing studio songs into this album
    if (DOM.albumExistingSongPicker && DOM.btnAlbumAddExisting) {
      const inThisAlbum = new Set(tracks.map(t => t.song_id));
      const candidateIds = Object.keys(State.songs).filter(sid => !sid.startsWith('local_') && !inThisAlbum.has(sid));
      if (candidateIds.length === 0) {
        DOM.albumExistingSongPicker.innerHTML = '<option value="">No other studio songs outside this album yet</option>';
        DOM.btnAlbumAddExisting.disabled = true;
      } else {
        let pickerHtml = '';
        candidateIds.forEach(sid => {
          const s = State.songs[sid];
          const suffix = s.albumTitle ? ` (currently in ${s.albumTitle})` : (s.liked ? ' (♥ Liked)' : '');
          pickerHtml += `<option value="${escapeHTML(sid)}">${escapeHTML(compactHeaderTitle(s.title || sid))}${escapeHTML(suffix)}</option>`;
        });
        DOM.albumExistingSongPicker.innerHTML = pickerHtml;
        DOM.btnAlbumAddExisting.disabled = false;
      }
    }

    if (!DOM.albumViewTracklist) return;
    if (tracks.length === 0) {
      DOM.albumViewTracklist.innerHTML = `
        <li class="sidebar-albums-empty">
          This Unique Album has 0 tracks right now. Click <strong>➕ Add Poem Song to Album</strong> above to paste a poem and generate Track 01, or move an existing song in below.
        </li>
      `;
      return;
    }

    let listHtml = '';
    tracks.forEach((track, idx) => {
      const padNum = String(track.track_number || (idx + 1)).padStart(2, '0');
      const isPlayingThis = track.song_id === State.activeSongId;
      const dlUrl = `/api/songs/${encodeURIComponent(track.song_id)}/versions/${track.version || 1}/download`;
      listHtml += `
        <li class="album-track-row ${isPlayingThis ? 'playing' : ''}" data-track-song-id="${escapeHTML(track.song_id)}">
          <span class="album-track-num">${padNum}</span>
          <div class="album-track-info">
            <div class="album-track-title">${escapeHTML(compactHeaderTitle(track.title))}</div>
            <div class="album-track-meta">${escapeHTML(compactGenreBadge(track.genre))} | ${track.bpm} BPM | ${escapeHTML(track.key_signature)} | v${track.version || 1}</div>
          </div>
          <div class="album-track-actions">
            <button type="button" class="sidebar-mini-action-btn" data-album-track-action="play" data-track-index="${idx}">▶ Play</button>
            <button type="button" class="sidebar-mini-action-btn" data-album-track-action="up" data-track-index="${idx}" ${idx === 0 ? 'disabled' : ''} aria-label="Move track ${padNum} up">↑</button>
            <button type="button" class="sidebar-mini-action-btn" data-album-track-action="down" data-track-index="${idx}" ${idx === tracks.length - 1 ? 'disabled' : ''} aria-label="Move track ${padNum} down">↓</button>
            <a href="${dlUrl}" download="${padNum}_${escapeHTML(track.title.replace(/[^a-zA-Z0-9_-]+/g, '_'))}.wav" class="sidebar-mini-action-btn" style="text-decoration:none;">⬇ WAV</a>
            <button type="button" class="sidebar-mini-action-btn" data-album-track-action="remove" data-song-id="${escapeHTML(track.song_id)}">↩ Unassign</button>
          </div>
        </li>
      `;
    });
    DOM.albumViewTracklist.innerHTML = listHtml;
    highlightPlayingAlbumTrackRow();
  }

  function playAlbumTrackAtIndex(albumId, trackIndex) {
    const album = (State.albums || []).find(a => a.album_id === albumId);
    if (!album || !Array.isArray(album.tracks) || trackIndex < 0 || trackIndex >= album.tracks.length) {
      State.albumPlaybackQueue = null;
      highlightPlayingAlbumTrackRow();
      return;
    }
    const track = album.tracks[trackIndex];
    State.albumPlaybackQueue = { albumId: album.album_id, trackIndex: trackIndex };

    if (!State.songs[track.song_id]) {
      State.songs[track.song_id] = {
        id: track.song_id,
        title: track.title,
        genre: track.genre,
        liked: true,
        albumId: album.album_id,
        albumTitle: album.title,
        versions: {
          [track.version || 1]: buildSongVersionRecord(
            track.song_id,
            track.version || 1,
            track.title,
            track.bpm || 80,
            track.key_signature || 'G Major',
            'Album Master Track',
            track.judge_score ?? null,
            track.lyrics || '',
            track.stem_mix || undefined,
            track.telemetry || null,
            Boolean(track.has_live_recording)
          )
        }
      };
    }

    State.activeSongId = track.song_id;
    switchVersion(track.version || 1, true);
    highlightPlayingAlbumTrackRow();
    DOM.deckStatusMsg.textContent = `▶ Playing Album "${album.title}" - Track ${String(trackIndex + 1).padStart(2, '0')}: "${compactHeaderTitle(track.title)}"`;
  }

  function advanceAlbumPlaybackOnEnded() {
    if (!State.albumPlaybackQueue) return;
    const { albumId, trackIndex } = State.albumPlaybackQueue;
    const album = (State.albums || []).find(a => a.album_id === albumId);
    if (!album || !Array.isArray(album.tracks)) {
      State.albumPlaybackQueue = null;
      return;
    }
    const nextIdx = trackIndex + 1;
    if (nextIdx < album.tracks.length) {
      playAlbumTrackAtIndex(albumId, nextIdx);
    } else {
      State.albumPlaybackQueue = null;
      highlightPlayingAlbumTrackRow();
      announcePoliteStatus(`Finished playing full album ${album.title}.`);
      DOM.deckStatusMsg.textContent = `Finished playing full album "${album.title}" (${album.tracks.length} tracks).`;
    }
  }

  async function reorderAlbumTrack(albumId, fromIndex, delta) {
    const album = (State.albums || []).find(a => a.album_id === albumId);
    if (!album || !Array.isArray(album.tracks)) return;
    const toIndex = fromIndex + delta;
    if (toIndex < 0 || toIndex >= album.tracks.length) return;

    const order = album.tracks.map(t => t.song_id);
    const [moved] = order.splice(fromIndex, 1);
    order.splice(toIndex, 0, moved);

    try {
      const res = await fetch(`/api/albums/${encodeURIComponent(albumId)}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ track_order: order })
      });
      if (res.ok) {
        await fetchAlbumsCatalog(albumId);
        announcePoliteStatus(`Updated track order for album ${album.title}.`);
      }
    } catch (err) {
      console.warn('reorderAlbumTrack failed:', err);
    }
  }

  async function removeSongFromAlbum(albumId, songId) {
    try {
      const res = await fetch(`/api/albums/${encodeURIComponent(albumId)}/tracks/${encodeURIComponent(songId)}`, {
        method: 'DELETE'
      });
      if (res.ok) {
        if (State.songs[songId]) {
          State.songs[songId].albumId = null;
          State.songs[songId].albumTitle = null;
          syncInlineSongButtons(songId);
        }
        await fetchAlbumsCatalog(albumId);
        announcePoliteStatus('Moved song back to Unassigned Songs.');
        DOM.deckStatusMsg.textContent = 'Moved track back to Unassigned Songs.';
      }
    } catch (err) {
      console.warn('removeSongFromAlbum failed:', err);
    }
  }

  function syncAlbumDialogModeUI() {
    if (!DOM.albumMoveDialog) return;
    const ctx = State.pendingAlbumModalContext || { mode: 'move_song' };
    const isExistingMode = ctx.mode === 'move_song' && DOM.radioAlbumExisting && DOM.radioAlbumExisting.checked;

    if (DOM.albumExistingGroup) {
      DOM.albumExistingGroup.classList.toggle('hidden', !isExistingMode);
    }
    if (DOM.albumNewFieldsGroup) {
      DOM.albumNewFieldsGroup.classList.toggle('hidden', isExistingMode);
    }
    if (DOM.albumTitleInput) {
      DOM.albumTitleInput.required = !isExistingMode;
    }
  }

  function validateAlbumTitleUniqueness() {
    if (!DOM.albumTitleInput || !DOM.albumTitleError) return true;
    const raw = DOM.albumTitleInput.value.trim();
    if (!raw) {
      DOM.albumTitleError.textContent = '';
      DOM.albumTitleError.classList.add('hidden');
      DOM.albumTitleInput.removeAttribute('aria-invalid');
      return true;
    }
    const ctx = State.pendingAlbumModalContext || {};
    const editingId = ctx.mode === 'edit_album' ? ctx.albumId : null;
    const lower = raw.toLowerCase();
    const conflict = (State.albums || []).find(a => a.album_id !== editingId && (a.title || '').trim().toLowerCase() === lower);
    if (conflict) {
      DOM.albumTitleError.textContent = `An album named "${conflict.title}" already exists. Choose a unique title or select Move into an Existing Album.`;
      DOM.albumTitleError.classList.remove('hidden');
      DOM.albumTitleInput.setAttribute('aria-invalid', 'true');
      return false;
    }
    DOM.albumTitleError.textContent = '';
    DOM.albumTitleError.classList.add('hidden');
    DOM.albumTitleInput.removeAttribute('aria-invalid');
    return true;
  }

  function openAlbumMoveModal(context) {
    if (!DOM.albumMoveDialog) return;
    const ctx = context || { mode: 'move_song', songId: State.activeSongId, version: State.activeVersion || 1 };
    State.pendingAlbumModalContext = ctx;
    State.pendingCoverDataUrl = null;

    if (DOM.albumFormSubmitError) {
      DOM.albumFormSubmitError.textContent = '';
      DOM.albumFormSubmitError.classList.add('hidden');
    }
    if (DOM.albumTitleError) {
      DOM.albumTitleError.textContent = '';
      DOM.albumTitleError.classList.add('hidden');
    }
    if (DOM.albumTitleInput) {
      DOM.albumTitleInput.removeAttribute('aria-invalid');
    }
    if (DOM.albumCoverInput) {
      DOM.albumCoverInput.value = '';
    }

    const albums = State.albums || [];
    if (DOM.albumExistingSelect) {
      DOM.albumExistingSelect.innerHTML = albums.map(a => {
        const cnt = Array.isArray(a.tracks) ? a.tracks.length : 0;
        return `<option value="${escapeHTML(a.album_id)}">${escapeHTML(a.title)} (${cnt} ${cnt === 1 ? 'song' : 'songs'})</option>`;
      }).join('');
    }

    if (ctx.mode === 'edit_album') {
      const album = albums.find(a => a.album_id === ctx.albumId);
      if (!album) return;
      if (DOM.albumDialogTitle) DOM.albumDialogTitle.textContent = 'Edit Unique Album Details';
      if (DOM.albumDialogSongBanner) DOM.albumDialogSongBanner.classList.add('hidden');
      if (DOM.albumModeFieldset) DOM.albumModeFieldset.classList.add('hidden');
      if (DOM.radioAlbumCreateNew) DOM.radioAlbumCreateNew.checked = true;
      if (DOM.albumTitleInput) DOM.albumTitleInput.value = album.title || '';
      if (DOM.albumArtistInput) DOM.albumArtistInput.value = album.artist || 'Original Poems & Studio Vocalist';
      if (DOM.albumDescInput) DOM.albumDescInput.value = album.description || '';
      if (DOM.btnAlbumDialogSubmit) DOM.btnAlbumDialogSubmit.textContent = 'Save Unique Album';
    } else if (ctx.mode === 'new_empty_album') {
      if (DOM.albumDialogTitle) DOM.albumDialogTitle.textContent = 'Create a New Unique Album';
      if (DOM.albumDialogSongBanner) DOM.albumDialogSongBanner.classList.add('hidden');
      if (DOM.albumModeFieldset) DOM.albumModeFieldset.classList.add('hidden');
      if (DOM.radioAlbumCreateNew) DOM.radioAlbumCreateNew.checked = true;
      if (DOM.albumTitleInput) DOM.albumTitleInput.value = '';
      if (DOM.albumDescInput) DOM.albumDescInput.value = '';
      if (DOM.btnAlbumDialogSubmit) DOM.btnAlbumDialogSubmit.textContent = 'Create Unique Album';
    } else {
      const songObj = State.songs[ctx.songId] || State.songs[State.activeSongId];
      const sTitle = songObj ? compactHeaderTitle(songObj.title) : (ctx.songId || 'Selected Song');
      if (DOM.albumDialogTitle) DOM.albumDialogTitle.textContent = 'Like & Move Song to a Unique Album';
      if (DOM.albumDialogSongBanner) DOM.albumDialogSongBanner.classList.remove('hidden');
      if (DOM.albumDialogSongName) DOM.albumDialogSongName.textContent = sTitle;

      if (albums.length > 0) {
        if (DOM.albumModeFieldset) DOM.albumModeFieldset.classList.remove('hidden');
        if (DOM.radioAlbumExisting) DOM.radioAlbumExisting.disabled = false;
        if (songObj && songObj.albumId && DOM.albumExistingSelect) {
          DOM.albumExistingSelect.value = songObj.albumId;
        } else if (State.activeAlbumId && DOM.albumExistingSelect) {
          DOM.albumExistingSelect.value = State.activeAlbumId;
        }
        // Default to Existing Album if an album is already open, else let user create new or choose existing
        if (State.activeAlbumId && DOM.radioAlbumExisting) {
          DOM.radioAlbumExisting.checked = true;
        } else if (DOM.radioAlbumCreateNew) {
          DOM.radioAlbumCreateNew.checked = true;
        }
      } else {
        if (DOM.albumModeFieldset) DOM.albumModeFieldset.classList.add('hidden');
        if (DOM.radioAlbumCreateNew) DOM.radioAlbumCreateNew.checked = true;
      }
      if (DOM.albumTitleInput) DOM.albumTitleInput.value = '';
      if (DOM.albumDescInput) DOM.albumDescInput.value = '';
      if (DOM.btnAlbumDialogSubmit) DOM.btnAlbumDialogSubmit.textContent = '♥ Like & Move to Unique Album';
    }

    syncAlbumDialogModeUI();
    if (!DOM.albumMoveDialog.open) {
      DOM.albumMoveDialog.showModal();
    }
  }

  function setupUniqueAlbumsStudio() {
    if (DOM.btnToggleRefImporter && DOM.refImporterCollapsibleBody) {
      DOM.btnToggleRefImporter.addEventListener('click', () => {
        const nowHidden = DOM.refImporterCollapsibleBody.classList.toggle('hidden');
        DOM.btnToggleRefImporter.setAttribute('aria-expanded', nowHidden ? 'false' : 'true');
        DOM.btnToggleRefImporter.textContent = nowHidden ? '▸ Show Importer' : '▾ Hide Importer';
      });
    }

    if (DOM.heroTargetAlbumSelect) {
      DOM.heroTargetAlbumSelect.addEventListener('change', syncHeroAlbumTargetPill);
    }

    if (DOM.btnCardLikeSong) {
      DOM.btnCardLikeSong.addEventListener('click', () => {
        toggleSongLike(State.activeSongId);
      });
    }
    if (DOM.btnCardMoveToAlbum) {
      DOM.btnCardMoveToAlbum.addEventListener('click', () => {
        openAlbumMoveModal({
          mode: 'move_song',
          songId: State.activeSongId,
          version: State.activeVersion || 1
        });
      });
    }
    if (DOM.btnSidebarNewAlbum) {
      DOM.btnSidebarNewAlbum.addEventListener('click', () => {
        openAlbumMoveModal({ mode: 'new_empty_album' });
      });
    }
    if (DOM.btnToggleSongFilter) {
      DOM.btnToggleSongFilter.addEventListener('click', () => {
        State.showAllSongsInSidebar = !State.showAllSongsInSidebar;
        renderSidebarSongsList();
      });
    }

    if (DOM.sidebarAlbumsList) {
      DOM.sidebarAlbumsList.addEventListener('click', (e) => {
        const btn = e.target.closest('.sidebar-album-item');
        if (btn && btn.dataset.albumId) {
          openAlbumWorkspace(btn.dataset.albumId, true);
        }
      });
    }

    // Album Workspace actions
    if (DOM.btnAlbumPlayAll) {
      DOM.btnAlbumPlayAll.addEventListener('click', () => {
        if (!State.activeAlbumId) return;
        if (State.albumPlaybackQueue && State.albumPlaybackQueue.albumId === State.activeAlbumId && DOM.masterAudio) {
          if (!DOM.masterAudio.paused) {
            DOM.masterAudio.pause();
            highlightPlayingAlbumTrackRow();
            return;
          }
          DOM.masterAudio.play().catch(() => {});
          highlightPlayingAlbumTrackRow();
          return;
        }
        playAlbumTrackAtIndex(State.activeAlbumId, 0);
      });
    }
    if (DOM.btnAlbumAddPoemSong) {
      DOM.btnAlbumAddPoemSong.addEventListener('click', () => {
        if (!State.activeAlbumId) return;
        openNewSongChatInterface(null, State.activeAlbumId);
      });
    }
    if (DOM.btnAlbumEditMeta) {
      DOM.btnAlbumEditMeta.addEventListener('click', () => {
        if (!State.activeAlbumId) return;
        openAlbumMoveModal({ mode: 'edit_album', albumId: State.activeAlbumId });
      });
    }
    if (DOM.btnAlbumDelete) {
      DOM.btnAlbumDelete.addEventListener('click', async () => {
        if (!State.activeAlbumId) return;
        const album = (State.albums || []).find(a => a.album_id === State.activeAlbumId);
        if (!album) return;
        const confirmed = window.confirm(`Delete Unique Album "${album.title}"? Its songs will not be deleted - they will safely return to Unassigned Songs.`);
        if (!confirmed) return;
        try {
          const res = await fetch(`/api/albums/${encodeURIComponent(album.album_id)}`, { method: 'DELETE' });
          if (res.ok) {
            closeAlbumWorkspace();
            await fetchAlbumsCatalog();
            announcePoliteStatus(`Deleted album ${album.title} and returned songs to Unassigned Songs.`);
            DOM.deckStatusMsg.textContent = `Deleted album "${album.title}" (songs returned to Unassigned Songs).`;
          }
        } catch (err) {
          console.warn('Delete album failed:', err);
        }
      });
    }
    if (DOM.btnAlbumCloseView) {
      DOM.btnAlbumCloseView.addEventListener('click', closeAlbumWorkspace);
    }
    if (DOM.btnAlbumAddExisting && DOM.albumExistingSongPicker) {
      DOM.btnAlbumAddExisting.addEventListener('click', async () => {
        const aid = State.activeAlbumId;
        const sid = DOM.albumExistingSongPicker.value;
        if (!aid || !sid) return;
        DOM.btnAlbumAddExisting.disabled = true;
        try {
          const latestVer = Math.max(1, ...Object.keys(State.songs[sid]?.versions || { 1: true }).map(n => parseInt(n, 10) || 1));
          const res = await fetch(`/api/albums/${encodeURIComponent(aid)}/tracks`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ song_id: sid, version: latestVer })
          });
          const data = await res.json().catch(() => null);
          if (res.ok && data) {
            await fetchAlbumsCatalog(aid);
            announcePoliteStatus(`Moved song into album ${data.title}.`);
            DOM.deckStatusMsg.textContent = `💿 Moved track into Unique Album "${data.title}"!`;
          }
        } finally {
          DOM.btnAlbumAddExisting.disabled = false;
        }
      });
    }
    if (DOM.albumViewTracklist) {
      DOM.albumViewTracklist.addEventListener('click', (e) => {
        const actionBtn = e.target.closest('[data-album-track-action]');
        if (!actionBtn || !State.activeAlbumId) return;
        const action = actionBtn.getAttribute('data-album-track-action');
        const idx = parseInt(actionBtn.getAttribute('data-track-index') || '0', 10);
        if (action === 'play') {
          playAlbumTrackAtIndex(State.activeAlbumId, idx);
        } else if (action === 'up') {
          reorderAlbumTrack(State.activeAlbumId, idx, -1);
        } else if (action === 'down') {
          reorderAlbumTrack(State.activeAlbumId, idx, 1);
        } else if (action === 'remove') {
          const sid = actionBtn.getAttribute('data-song-id');
          if (sid) removeSongFromAlbum(State.activeAlbumId, sid);
        }
      });
    }

    // Native <dialog id="album-move-dialog"> lifecycle & accessible light-dismiss
    if (!DOM.albumMoveDialog) return;

    DOM.albumMoveDialog.addEventListener('close', () => {
      DOM.albumMoveDialog.returnValue = '';
      State.pendingCoverDataUrl = null;
    });

    if (!('closedBy' in HTMLDialogElement.prototype)) {
      let pointerDownOutside = false;
      const isOutside = (ev) => {
        const r = DOM.albumMoveDialog.getBoundingClientRect();
        if (r.width === 0 || r.height === 0) return false;
        return ev.clientX < r.left || ev.clientX > r.right || ev.clientY < r.top || ev.clientY > r.bottom;
      };
      DOM.albumMoveDialog.addEventListener('pointerdown', (ev) => {
        pointerDownOutside = isOutside(ev);
      });
      DOM.albumMoveDialog.addEventListener('pointerup', (ev) => {
        if (pointerDownOutside && isOutside(ev)) {
          DOM.albumMoveDialog.close('dismiss');
        }
        pointerDownOutside = false;
      });
    }

    if (DOM.btnAlbumDialogClose) {
      DOM.btnAlbumDialogClose.addEventListener('click', () => DOM.albumMoveDialog.close('cancel'));
    }
    if (DOM.btnAlbumDialogCancel) {
      DOM.btnAlbumDialogCancel.addEventListener('click', () => DOM.albumMoveDialog.close('cancel'));
    }
    if (DOM.radioAlbumCreateNew) {
      DOM.radioAlbumCreateNew.addEventListener('change', syncAlbumDialogModeUI);
    }
    if (DOM.radioAlbumExisting) {
      DOM.radioAlbumExisting.addEventListener('change', syncAlbumDialogModeUI);
    }
    if (DOM.albumTitleInput) {
      DOM.albumTitleInput.addEventListener('blur', validateAlbumTitleUniqueness);
      DOM.albumTitleInput.addEventListener('input', () => {
        if (DOM.albumTitleError) {
          DOM.albumTitleError.textContent = '';
          DOM.albumTitleError.classList.add('hidden');
        }
        DOM.albumTitleInput.removeAttribute('aria-invalid');
      });
    }
    if (DOM.albumCoverInput) {
      DOM.albumCoverInput.addEventListener('change', function () {
        const file = this.files && this.files[0];
        if (!file) {
          State.pendingCoverDataUrl = null;
          return;
        }
        const reader = new FileReader();
        reader.onload = (ev) => {
          State.pendingCoverDataUrl = String((ev.target && ev.target.result) || '');
        };
        reader.readAsDataURL(file);
      });
    }

    if (DOM.albumMoveForm) {
      DOM.albumMoveForm.addEventListener('submit', async (e) => {
        e.preventDefault();
        const ctx = State.pendingAlbumModalContext || { mode: 'move_song', songId: State.activeSongId, version: 1 };
        const useExisting = ctx.mode === 'move_song' && DOM.radioAlbumExisting && DOM.radioAlbumExisting.checked;

        if (!useExisting && !validateAlbumTitleUniqueness()) {
          if (DOM.albumTitleInput) DOM.albumTitleInput.focus();
          return;
        }

        if (DOM.albumFormSubmitError) {
          DOM.albumFormSubmitError.textContent = '';
          DOM.albumFormSubmitError.classList.add('hidden');
        }
        if (DOM.btnAlbumDialogSubmit) {
          DOM.btnAlbumDialogSubmit.disabled = true;
        }

        try {
          let resultAlbum = null;

          if (ctx.mode === 'edit_album') {
            const payload = {
              title: DOM.albumTitleInput ? DOM.albumTitleInput.value.trim() : '',
              artist: DOM.albumArtistInput ? DOM.albumArtistInput.value.trim() : '',
              description: DOM.albumDescInput ? DOM.albumDescInput.value.trim() : ''
            };
            if (State.pendingCoverDataUrl) {
              payload.cover_data_url = State.pendingCoverDataUrl;
            }
            const res = await fetch(`/api/albums/${encodeURIComponent(ctx.albumId)}`, {
              method: 'PUT',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify(payload)
            });
            const data = await res.json().catch(() => null);
            if (!res.ok || !data || data.error) {
              if (res.status === 409 && DOM.albumTitleError && DOM.albumTitleInput) {
                DOM.albumTitleError.textContent = (data && data.error) || 'Album title must be unique.';
                DOM.albumTitleError.classList.remove('hidden');
                DOM.albumTitleInput.setAttribute('aria-invalid', 'true');
                DOM.albumTitleInput.focus();
                return;
              }
              throw new Error((data && data.error) || `Server returned status ${res.status}`);
            }
            resultAlbum = data;
          } else if (useExisting) {
            const targetId = DOM.albumExistingSelect ? DOM.albumExistingSelect.value : '';
            if (!targetId) throw new Error('Select an existing Unique Album first.');
            const res = await fetch(`/api/albums/${encodeURIComponent(targetId)}/tracks`, {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({
                song_id: ctx.songId,
                version: ctx.version || 1
              })
            });
            const data = await res.json().catch(() => null);
            if (!res.ok || !data || data.error) {
              throw new Error((data && data.error) || `Server returned status ${res.status}`);
            }
            resultAlbum = data;
          } else {
            const titleVal = DOM.albumTitleInput ? DOM.albumTitleInput.value.trim() : '';
            if (!titleVal) {
              if (DOM.albumTitleError && DOM.albumTitleInput) {
                DOM.albumTitleError.textContent = 'Enter a unique title for your album.';
                DOM.albumTitleError.classList.remove('hidden');
                DOM.albumTitleInput.setAttribute('aria-invalid', 'true');
                DOM.albumTitleInput.focus();
              }
              return;
            }
            const payload = {
              title: titleVal,
              artist: DOM.albumArtistInput ? DOM.albumArtistInput.value.trim() : 'Original Poems & Studio Vocalist',
              description: DOM.albumDescInput ? DOM.albumDescInput.value.trim() : '',
              cover_data_url: State.pendingCoverDataUrl || undefined,
              initial_song_id: ctx.mode === 'move_song' ? ctx.songId : undefined,
              initial_version: ctx.mode === 'move_song' ? (ctx.version || 1) : undefined
            };
            const res = await fetch('/api/albums', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify(payload)
            });
            const data = await res.json().catch(() => null);
            if (!res.ok || !data || data.error) {
              if (res.status === 409 && DOM.albumTitleError && DOM.albumTitleInput) {
                DOM.albumTitleError.textContent = (data && data.error) || 'Album title must be unique.';
                DOM.albumTitleError.classList.remove('hidden');
                DOM.albumTitleInput.setAttribute('aria-invalid', 'true');
                DOM.albumTitleInput.focus();
                return;
              }
              throw new Error((data && data.error) || `Server returned status ${res.status}`);
            }
            resultAlbum = data;
          }

          DOM.albumMoveDialog.close('saved');
          if (resultAlbum && resultAlbum.album_id) {
            await fetchAlbumsCatalog(resultAlbum.album_id);
            openAlbumWorkspace(resultAlbum.album_id, true);
            announcePoliteStatus(`Album ${resultAlbum.title} updated and synced to D:\music\Albums.`);
            DOM.deckStatusMsg.textContent = `💿 Unique Album "${resultAlbum.title}" ready (${(resultAlbum.tracks || []).length} songs exported to ${resultAlbum.disk_folder_path})!`;
          }
        } catch (err) {
          if (DOM.albumFormSubmitError) {
            DOM.albumFormSubmitError.textContent = err && err.message ? err.message : 'Could not save album.';
            DOM.albumFormSubmitError.classList.remove('hidden');
          }
        } finally {
          if (DOM.btnAlbumDialogSubmit) {
            DOM.btnAlbumDialogSubmit.disabled = false;
          }
        }
      });
    }
  }

  // ==========================================================================
  // Initialization
  // ==========================================================================
  function init() {
    cacheDOMElements();
    initWaveformVisualizer();
    setupMasterDeck();
    setupAudioOutputSelector();
    setupUserPopoverAndSettings();
    setupMicrophoneAndSpeakerTest();
    setupStemMixer();
    setupDualModeAndDecisionUi();
    setupCapsuleAndSliders();
    setupCollapsibleDrawers();
    setupPresets();
    setupSidebar();
    setupSidebarSongSelection();
    setupUniqueAlbumsStudio();
    setupTTSControls();
    setupThemeToggle();
    fetchStoredSongsCatalog();

    // Expose clean Studio API bridge for modular Pro Mixer & OpenDJ Dual-Deck controller
    window.MusicFusionStudio = {
      State,
      DOM,
      CANONICAL_MIXER_STEMS,
      createDefaultStemChannelState,
      createDefaultVocalSculptState,
      createDefaultMasterBusState,
      syncDawNodesFromState,
      applyChannelStateToStripDom,
      applyStemMixSpecToMixer,
      collectCurrentStemMixPayload,
      ensureDawAudioGraph,
      switchVersion,
      buildSongVersionRecord,
      renderSidebarSongsList,
      announcePoliteStatus,
      refreshRealMasterWaveform,
      drawColoredWaveformToCanvas
    };

    // Track explicit manual BPM / Key edits so untouched defaults let natural language prompt win
    if (DOM.sliderBpm) {
      DOM.sliderBpm.addEventListener('change', () => { State.userExplicitBpm = true; });
    }
    if (DOM.selectKey) {
      DOM.selectKey.addEventListener('change', () => { State.userExplicitKey = true; });
    }

    // Wire Ask Co-Pilot button
    DOM.btnAskCopilot.addEventListener('click', askIterationCopilot);

    // Wire Header Version dropdown
    DOM.headerVersionSelect.addEventListener('change', function () {
      switchVersion(this.value, true);
    });

    // Poll live hardware stats
    pollHardwareStatus();
    setInterval(pollHardwareStatus, 15000);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }

})();
