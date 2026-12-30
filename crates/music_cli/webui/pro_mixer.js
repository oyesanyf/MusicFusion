/**
 * MusicFusion Pro Mixer, Vocal Sculpting Console, Master Bus, Live Overdub Recorder,
 * On-Demand Source Separation, Auto-Fix AI Mix & OpenDJ Dual-Deck A/B Performance Engine.
 * Clean-room MIT/Apache-2.0 implementation.
 */
(function () {
  'use strict';

  function getStudio() {
    return window.MusicFusionStudio || null;
  }

  function setSliderA11y(input, text) {
    if (input) input.setAttribute('aria-valuetext', text);
  }

  function formatColorFx(val) {
    const v = Number(val) || 0;
    if (Math.abs(v) < 0.03) return 'Flat';
    return v < 0 ? `LPF ${Math.round(Math.abs(v) * 100)}%` : `HPF ${Math.round(v * 100)}%`;
  }

  // ==========================================================================
  // 1. Enhance All 9 DAW Channel Strips with Pro EQ, Phase Invert, Comp & Color FX
  // ==========================================================================
  function enhanceChannelStrips() {
    const studio = getStudio();
    if (!studio) return;
    const { State, createDefaultStemChannelState, syncDawNodesFromState } = studio;

    document.querySelectorAll('.stem-strip').forEach(strip => {
      const stem = strip.dataset.stem;
      if (!stem || strip.dataset.proEnhanced === '1') return;
      strip.dataset.proEnhanced = '1';

      if (!State.mixerState[stem]) {
        State.mixerState[stem] = createDefaultStemChannelState(stem);
      }
      const ch = State.mixerState[stem];

      // Add Phase Polarity Invert (Ø) toggle button in header actions
      const actions = strip.querySelector('.stem-meter-actions');
      const muteBtn = strip.querySelector('.stem-btn.mute');
      if (actions && !strip.querySelector('.stem-btn.phase-inv')) {
        const phaseBtn = document.createElement('button');
        phaseBtn.type = 'button';
        phaseBtn.className = 'stem-btn phase-inv' + (ch.phase_invert ? ' active' : '');
        phaseBtn.dataset.stem = stem;
        phaseBtn.textContent = 'Ø';
        phaseBtn.setAttribute('aria-pressed', ch.phase_invert ? 'true' : 'false');
        phaseBtn.setAttribute('aria-label', `${stem} Phase Polarity Invert 180 degrees`);
        phaseBtn.title = 'Phase Polarity Invert (180°)';
        phaseBtn.addEventListener('click', () => {
          const next = !State.mixerState[stem].phase_invert;
          State.mixerState[stem].phase_invert = next;
          phaseBtn.classList.toggle('active', next);
          phaseBtn.setAttribute('aria-pressed', next ? 'true' : 'false');
          syncDawNodesFromState();
        });
        if (muteBtn && muteBtn.nextSibling) {
          actions.insertBefore(phaseBtn, muteBtn.nextSibling);
        } else {
          actions.appendChild(phaseBtn);
        }
      }

      // Add primary Low-Mid Mud Carve (280Hz), Presence (3.5kHz) & OpenDJ Color FX directly into main grid
      const grid = strip.querySelector('.daw-controls-grid');
      if (grid) {
        const extraPrimary = [
          {
            cls: 'stem-eq-lowmid', valCls: 'val-eq-lowmid', prop: 'eq_low_mid_db',
            label: 'Mud 280Hz', min: -12, max: 12, step: 0.5, val: ch.eq_low_mid_db || 0,
            fmt: v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB`
          },
          {
            cls: 'stem-eq-pres', valCls: 'val-eq-pres', prop: 'eq_presence_db',
            label: 'Pres 3.5k', min: -12, max: 12, step: 0.5, val: ch.eq_presence_db || 0,
            fmt: v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB`
          },
          {
            cls: 'stem-color-fx', valCls: 'val-color-fx', prop: 'color_fx_amount',
            label: 'Color FX', min: -1, max: 1, step: 0.04, val: ch.color_fx_amount || 0,
            fmt: formatColorFx
          }
        ];

        extraPrimary.forEach(spec => {
          const lbl = document.createElement('label');
          lbl.className = 'daw-knob-field';
          const span = document.createElement('span');
          span.textContent = spec.label + ' ';
          const strong = document.createElement('strong');
          strong.className = spec.valCls;
          strong.textContent = spec.fmt(spec.val);
          span.appendChild(strong);
          const input = document.createElement('input');
          input.type = 'range';
          input.className = spec.cls;
          input.dataset.stem = stem;
          input.min = String(spec.min);
          input.max = String(spec.max);
          input.step = String(spec.step);
          input.value = String(spec.val);
          input.setAttribute('aria-label', `${stem} ${spec.label}`);
          setSliderA11y(input, spec.fmt(spec.val));
          input.addEventListener('input', () => {
            const num = parseFloat(input.value);
            State.mixerState[stem][spec.prop] = num;
            const txt = spec.fmt(num);
            strong.textContent = txt;
            setSliderA11y(input, txt);
            syncDawNodesFromState();
          });
          lbl.appendChild(span);
          lbl.appendChild(input);
          grid.appendChild(lbl);
        });
      }

      // Collapsible Pro Dynamics, HPF, Delay Send, Color FX Mode & Stereo Width
      const details = document.createElement('details');
      details.className = 'daw-pro-details';
      const summary = document.createElement('summary');
      summary.textContent = 'Pro Dynamics, HPF, Beat Delay, Color FX Mode & Stereo Width';
      details.appendChild(summary);

      const proGrid = document.createElement('div');
      proGrid.className = 'daw-controls-grid';

      const proSliders = [
        { cls: 'stem-hpf', valCls: 'val-hpf', prop: 'hpf_hz', label: 'HPF Cut', min: 20, max: 400, step: 5, val: ch.hpf_hz || 20, fmt: v => `${Math.round(v)} Hz` },
        { cls: 'stem-comp-thresh', valCls: 'val-comp-thresh', prop: 'comp_threshold_db', label: 'Comp Thr', min: -36, max: 0, step: 1, val: ch.comp_threshold_db || -15, fmt: v => `${v.toFixed(0)} dB` },
        { cls: 'stem-comp-ratio', valCls: 'val-comp-ratio', prop: 'comp_ratio', label: 'Comp Ratio', min: 1, max: 12, step: 0.5, val: ch.comp_ratio || 1, fmt: v => `${v.toFixed(1)}:1` },
        { cls: 'stem-delay-send', valCls: 'val-delay-send', prop: 'delay_send', label: 'Beat Delay', min: 0, max: 1, step: 0.05, val: ch.delay_send || 0, fmt: v => `${Math.round(v * 100)}%` },
        { cls: 'stem-width', valCls: 'val-width', prop: 'stereo_width', label: 'Width', min: 0, max: 2, step: 0.05, val: ch.stereo_width || 1, fmt: v => `${Math.round(v * 100)}%` }
      ];

      proSliders.forEach(spec => {
        const lbl = document.createElement('label');
        lbl.className = 'daw-knob-field';
        const span = document.createElement('span');
        span.textContent = spec.label + ' ';
        const strong = document.createElement('strong');
        strong.className = spec.valCls;
        strong.textContent = spec.fmt(spec.val);
        span.appendChild(strong);
        const input = document.createElement('input');
        input.type = 'range';
        input.className = spec.cls;
        input.dataset.stem = stem;
        input.min = String(spec.min);
        input.max = String(spec.max);
        input.step = String(spec.step);
        input.value = String(spec.val);
        input.setAttribute('aria-label', `${stem} ${spec.label}`);
        setSliderA11y(input, spec.fmt(spec.val));
        input.addEventListener('input', () => {
          const num = parseFloat(input.value);
          State.mixerState[stem][spec.prop] = num;
          const txt = spec.fmt(num);
          strong.textContent = txt;
          setSliderA11y(input, txt);
          syncDawNodesFromState();
        });
        lbl.appendChild(span);
        lbl.appendChild(input);
        proGrid.appendChild(lbl);
      });

      // Color FX Algorithm + Delay Division selectors
      const modeWrap = document.createElement('label');
      modeWrap.className = 'daw-knob-field';
      modeWrap.innerHTML = '<span>FX Mode / Div</span>';
      const selRow = document.createElement('div');
      selRow.style.display = 'flex';
      selRow.style.gap = '4px';

      const fxSel = document.createElement('select');
      fxSel.className = 'profile-select stem-color-mode';
      fxSel.style.fontSize = '10.5px';
      fxSel.setAttribute('aria-label', `${stem} Color FX Mode`);
      [
        ['filter', 'Filter'],
        ['dub_echo', 'DubEcho'],
        ['space', 'Space'],
        ['crush', 'Crush'],
        ['noise_sweep', 'Noise']
      ].forEach(([v, t]) => {
        const o = document.createElement('option');
        o.value = v;
        o.textContent = t;
        if (ch.color_fx_mode === v) o.selected = true;
        fxSel.appendChild(o);
      });
      fxSel.addEventListener('change', () => {
        State.mixerState[stem].color_fx_mode = fxSel.value;
        syncDawNodesFromState();
      });

      const divSel = document.createElement('select');
      divSel.className = 'profile-select stem-delay-div';
      divSel.style.fontSize = '10.5px';
      divSel.setAttribute('aria-label', `${stem} Delay Division`);
      ['1/8', '1/4', '3/8', '1/2', '1/1'].forEach(d => {
        const o = document.createElement('option');
        o.value = d;
        o.textContent = d;
        if ((ch.delay_division || '1/4') === d) o.selected = true;
        divSel.appendChild(o);
      });
      divSel.addEventListener('change', () => {
        State.mixerState[stem].delay_division = divSel.value;
        syncDawNodesFromState();
      });

      selRow.appendChild(fxSel);
      selRow.appendChild(divSel);
      modeWrap.appendChild(selRow);
      proGrid.appendChild(modeWrap);

      details.appendChild(proGrid);
      const audioEl = strip.querySelector('.stem-audio-element');
      if (audioEl) strip.insertBefore(details, audioEl);
      else strip.appendChild(details);
    });
  }

  function syncProControlsFromState(stemMix) {
    const studio = getStudio();
    if (!studio || !stemMix) return;
    const { State } = studio;

    if (stemMix.channels) {
      Object.entries(stemMix.channels).forEach(([stem, ch]) => {
        const strip = document.querySelector(`.stem-strip[data-stem="${stem}"]`);
        if (!strip || !ch) return;
        const setVal = (sel, valSel, v, fmt) => {
          const inp = strip.querySelector(sel);
          const lbl = strip.querySelector(valSel);
          if (inp && typeof v === 'number') {
            inp.value = String(v);
            setSliderA11y(inp, fmt(v));
          }
          if (lbl && typeof v === 'number') lbl.textContent = fmt(v);
        };
        setVal('.stem-eq-lowmid', '.val-eq-lowmid', ch.eq_low_mid_db, v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB`);
        setVal('.stem-eq-pres', '.val-eq-pres', ch.eq_presence_db, v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB`);
        setVal('.stem-color-fx', '.val-color-fx', ch.color_fx_amount, formatColorFx);
        setVal('.stem-hpf', '.val-hpf', ch.hpf_hz, v => `${Math.round(v)} Hz`);
        setVal('.stem-comp-thresh', '.val-comp-thresh', ch.comp_threshold_db, v => `${v.toFixed(0)} dB`);
        setVal('.stem-comp-ratio', '.val-comp-ratio', ch.comp_ratio, v => `${v.toFixed(1)}:1`);
        setVal('.stem-delay-send', '.val-delay-send', ch.delay_send, v => `${Math.round(v * 100)}%`);
        setVal('.stem-width', '.val-width', ch.stereo_width, v => `${Math.round(v * 100)}%`);
        const phaseBtn = strip.querySelector('.stem-btn.phase-inv');
        if (phaseBtn) {
          phaseBtn.classList.toggle('active', Boolean(ch.phase_invert));
          phaseBtn.setAttribute('aria-pressed', ch.phase_invert ? 'true' : 'false');
        }
        const fxSel = strip.querySelector('.stem-color-mode');
        if (fxSel && ch.color_fx_mode) fxSel.value = ch.color_fx_mode;
        const divSel = strip.querySelector('.stem-delay-div');
        if (divSel && ch.delay_division) divSel.value = ch.delay_division;
      });
    }

    if (stemMix.vocal_sculpt) {
      State.vocalSculpt = Object.assign(studio.createDefaultVocalSculptState(), stemMix.vocal_sculpt);
      syncVocalSculptDomFromState();
    }
    if (stemMix.master_bus) {
      State.masterBus = Object.assign(studio.createDefaultMasterBusState(), stemMix.master_bus);
      syncMasterBusDomFromState();
    }
  }

  // ==========================================================================
  // 2. Vocal Sculpting Console & Master Bus Console Bindings
  // ==========================================================================
  const VOCAL_BINDINGS = [
    { id: 'vs-pitch', valId: 'val-vs-pitch', prop: 'pitch_shift_semitones', fmt: v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} st` },
    { id: 'vs-formant', valId: 'val-vs-formant', prop: 'formant_shift', fmt: v => `${v >= 0 ? '+' : ''}${Math.round(v * 100)}%` },
    { id: 'vs-rasp', valId: 'val-vs-rasp', prop: 'rasp_intensity', fmt: v => `${Math.round(v * 100)}%` },
    { id: 'vs-deesser', valId: 'val-vs-deesser', prop: 'de_esser_db', fmt: v => `${v.toFixed(1)} dB` },
    { id: 'vs-presence', valId: 'val-vs-presence', prop: 'presence_boost_db', fmt: v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB` },
    { id: 'vs-air', valId: 'val-vs-air', prop: 'air_shelf_db', fmt: v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB` },
    { id: 'vs-comp', valId: 'val-vs-comp', prop: 'comp_depth', fmt: v => `${Math.round(v * 100)}%` },
    { id: 'vs-harmony-lvl', valId: 'val-vs-harmony-lvl', prop: 'harmony_level', fmt: v => `${Math.round(v * 100)}%` },
    { id: 'vs-harmony-spread', valId: 'val-vs-harmony-spread', prop: 'harmony_spread', fmt: v => `${Math.round(v * 100)}%` },
    { id: 'vs-duck', valId: 'val-vs-duck', prop: 'sidechain_duck_db', fmt: v => `-${v.toFixed(1)} dB` },
    { id: 'vs-room', valId: 'val-vs-room', prop: 'reverb_room_blend', fmt: v => `${Math.round(v * 100)}%` }
  ];

  const MASTER_BINDINGS = [
    { id: 'mb-mud-cut', valId: 'val-mb-mud-cut', prop: 'mud_cut_db', fmt: v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB` },
    { id: 'mb-harsh-tame', valId: 'val-mb-harsh-tame', prop: 'harsh_tame_db', fmt: v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB` },
    { id: 'mb-air-boost', valId: 'val-mb-air-boost', prop: 'air_boost_db', fmt: v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB` },
    { id: 'mb-comp-thresh', valId: 'val-mb-comp-thresh', prop: 'bus_comp_threshold_db', fmt: v => `${v.toFixed(1)} dB` },
    { id: 'mb-comp-ratio', valId: 'val-mb-comp-ratio', prop: 'bus_comp_ratio', fmt: v => `${v.toFixed(1)}:1` },
    { id: 'mb-stereo-width', valId: 'val-mb-stereo-width', prop: 'stereo_width', fmt: v => `${Math.round(v * 100)}%` },
    { id: 'mb-sub-mono', valId: 'val-mb-sub-mono', prop: 'sub_mono_hz', fmt: v => `${Math.round(v)} Hz` },
    { id: 'mb-target-lufs', valId: 'val-mb-target-lufs', prop: 'target_lufs', fmt: v => `${v.toFixed(1)} LUFS` },
    { id: 'mb-zone-main', valId: 'val-mb-zone-main', prop: 'main_zone_gain_db', fmt: v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB` },
    { id: 'mb-zone-cue', valId: 'val-mb-zone-cue', prop: 'cue_zone_gain_db', fmt: v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB` },
    { id: 'mb-zone-sub', valId: 'val-mb-zone-sub', prop: 'sub_zone_gain_db', fmt: v => `${v >= 0 ? '+' : ''}${v.toFixed(1)} dB` }
  ];

  function syncVocalSculptDomFromState() {
    const studio = getStudio();
    if (!studio) return;
    const vs = studio.State.vocalSculpt;
    VOCAL_BINDINGS.forEach(b => {
      const inp = document.getElementById(b.id);
      const valEl = document.getElementById(b.valId);
      const v = Number(vs[b.prop]) || 0;
      if (inp) { inp.value = String(v); setSliderA11y(inp, b.fmt(v)); }
      if (valEl) valEl.textContent = b.fmt(v);
    });
    const archSel = document.getElementById('vs-archetype');
    if (archSel) archSel.value = vs.archetype_override || 'auto';
  }

  function syncMasterBusDomFromState() {
    const studio = getStudio();
    if (!studio) return;
    const mb = studio.State.masterBus;
    MASTER_BINDINGS.forEach(b => {
      const inp = document.getElementById(b.id);
      const valEl = document.getElementById(b.valId);
      const v = Number(mb[b.prop]) || 0;
      if (inp) { inp.value = String(v); setSliderA11y(inp, b.fmt(v)); }
      if (valEl) valEl.textContent = b.fmt(v);
    });
    const monoBtn = document.getElementById('btn-mb-mono-check');
    if (monoBtn) {
      monoBtn.classList.toggle('active', Boolean(mb.mono_sum_check));
      monoBtn.setAttribute('aria-pressed', mb.mono_sum_check ? 'true' : 'false');
    }
  }

  function bindVocalAndMasterConsoles() {
    const studio = getStudio();
    if (!studio) return;
    const { State, syncDawNodesFromState } = studio;

    VOCAL_BINDINGS.forEach(b => {
      const inp = document.getElementById(b.id);
      const valEl = document.getElementById(b.valId);
      if (!inp) return;
      inp.addEventListener('input', () => {
        const num = parseFloat(inp.value);
        State.vocalSculpt[b.prop] = num;
        const txt = b.fmt(num);
        if (valEl) valEl.textContent = txt;
        setSliderA11y(inp, txt);
        syncDawNodesFromState();
      });
    });

    const archSel = document.getElementById('vs-archetype');
    if (archSel) {
      archSel.addEventListener('change', () => {
        State.vocalSculpt.archetype_override = archSel.value === 'auto' ? null : archSel.value;
      });
    }

    MASTER_BINDINGS.forEach(b => {
      const inp = document.getElementById(b.id);
      const valEl = document.getElementById(b.valId);
      if (!inp) return;
      inp.addEventListener('input', () => {
        const num = parseFloat(inp.value);
        State.masterBus[b.prop] = num;
        const txt = b.fmt(num);
        if (valEl) valEl.textContent = txt;
        setSliderA11y(inp, txt);
        syncDawNodesFromState();
      });
    });

    const monoBtn = document.getElementById('btn-mb-mono-check');
    if (monoBtn) {
      monoBtn.addEventListener('click', () => {
        const next = !State.masterBus.mono_sum_check;
        State.masterBus.mono_sum_check = next;
        monoBtn.classList.toggle('active', next);
        monoBtn.setAttribute('aria-pressed', next ? 'true' : 'false');
        syncDawNodesFromState();
      });
    }
  }

  // ==========================================================================
  // 3. On-Demand Source Separation & One-Click Auto-Fix AI Mix
  // ==========================================================================
  function arrayBufferToBase64(buffer) {
    const bytes = new Uint8Array(buffer);
    let binary = '';
    const chunk = 0x8000;
    for (let i = 0; i < bytes.length; i += chunk) {
      binary += String.fromCharCode.apply(null, bytes.subarray(i, i + chunk));
    }
    return btoa(binary);
  }

  function setupSeparationAndAutoMix() {
    const studio = getStudio();
    if (!studio) return;
    const { State, DOM, applyStemMixSpecToMixer, announcePoliteStatus } = studio;

    async function runSeparation(audioBase64) {
      if (!State.activeSongId) {
        DOM.deckStatusMsg.textContent = 'Create or select a song first before splitting stems.';
        return;
      }
      const btn = document.getElementById('btn-separate-stems');
      if (btn) { btn.disabled = true; btn.textContent = '⏳ Separating 8 Stems...'; }
      try {
        const res = await fetch('/api/songs/separate-stems', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({
            song_id: State.activeSongId,
            version: State.activeVersion || 1,
            prefer_neural: true,
            audio_base64: audioBase64 || undefined
          })
        });
        const data = await res.json();
        if (!res.ok || data.error) throw new Error(data.error || `HTTP ${res.status}`);
        const bust = Date.now();
        const separatedSet = new Set(Array.isArray(data.separated_stems) ? data.separated_stems : []);
        document.querySelectorAll('.stem-strip').forEach(strip => {
          const stem = strip.dataset.stem;
          if (stem === 'live_recording') return;
          const aud = strip.querySelector('.stem-audio-element');
          if (aud && data.audio_urls && data.audio_urls[stem] && (separatedSet.size === 0 || separatedSet.has(stem))) {
            aud.src = `${data.audio_urls[stem]}?t=${bust}`;
          }
        });
        DOM.deckStatusMsg.textContent = `✓ Source Separation (${data.backend}) split into ${(data.separated_stems || []).length} editable stems!`;
        announcePoliteStatus('Source separation completed.');
      } catch (err) {
        DOM.deckStatusMsg.textContent = `Source separation failed: ${err && err.message ? err.message : err}`;
      } finally {
        if (btn) { btn.disabled = false; btn.textContent = '🔀 Split Stems (Source Separation)'; }
      }
    }

    const btnSep = document.getElementById('btn-separate-stems');
    if (btnSep) btnSep.addEventListener('click', () => runSeparation(null));

    const inpLocalWav = document.getElementById('input-separate-local-wav');
    if (inpLocalWav) {
      inpLocalWav.addEventListener('change', async () => {
        const file = inpLocalWav.files && inpLocalWav.files[0];
        if (!file) return;
        const buf = await file.arrayBuffer();
        await runSeparation(arrayBufferToBase64(buf));
        inpLocalWav.value = '';
      });
    }

    const btnAutoFix = document.getElementById('btn-auto-fix-mix');
    const diagPanel = document.getElementById('automix-diagnostics-panel');
    if (btnAutoFix) {
      btnAutoFix.addEventListener('click', async () => {
        if (!State.activeSongId) {
          DOM.deckStatusMsg.textContent = 'Create or select a song first to analyze and auto-fix its mix.';
          return;
        }
        btnAutoFix.disabled = true;
        btnAutoFix.textContent = '⏳ Analyzing Mud, Harshness, Phase & Vocals...';
        try {
          const res = await fetch('/api/songs/auto-mix', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
              song_id: State.activeSongId,
              version: State.activeVersion || 1,
              apply_bounce: false
            })
          });
          const data = await res.json();
          if (!res.ok || data.error) throw new Error(data.error || `HTTP ${res.status}`);

          if (data.recommended_mix) {
            applyStemMixSpecToMixer(data.recommended_mix);
            syncProControlsFromState(data.recommended_mix);
          }

          if (diagPanel && data.diagnostics) {
            const d = data.diagnostics;
            const issuesTxt = (d.issues_detected && d.issues_detected.length)
              ? d.issues_detected.join(' • ')
              : 'Balanced spectral profile — finishing polish applied.';
            const fixesTxt = (data.fixes_applied || []).join(' | ');
            diagPanel.textContent = '';
            const strong = document.createElement('strong');
            strong.textContent = `🩺 Spectral Diagnosis (Mud: ${d.low_mid_mud_pct.toFixed(1)}% • Harsh: ${d.harsh_high_pct.toFixed(1)}% • Phase: ${d.phase_correlation >= 0 ? '+' : ''}${d.phase_correlation.toFixed(2)} • Est LUFS: ${d.integrated_lufs_est.toFixed(1)}): `;
            const p1 = document.createElement('div');
            p1.appendChild(strong);
            p1.appendChild(document.createTextNode(issuesTxt));
            const p2 = document.createElement('div');
            p2.style.marginTop = '4px';
            p2.textContent = `✓ Applied Live Fixes: ${fixesTxt} — Click "Bounce Full 9-Ch Mix as New Version" to commit 48 kHz WAV.`;
            diagPanel.appendChild(p1);
            diagPanel.appendChild(p2);
            diagPanel.classList.remove('hidden');
          }
          DOM.deckStatusMsg.textContent = '✓ Auto-Fix AI Mix analyzed and applied corrective EQ, De-Esser, Phase & Vocal Ducking live!';
          announcePoliteStatus('Auto-Fix AI Mix applied.');
        } catch (err) {
          DOM.deckStatusMsg.textContent = `Auto-Fix failed: ${err && err.message ? err.message : err}`;
        } finally {
          btnAutoFix.disabled = false;
          btnAutoFix.textContent = '🩺 Auto-Fix AI Mix (Mud / Harsh / Phase / Vocals)';
        }
      });
    }
  }

  // ==========================================================================
  // 4. Channel 9 Live Human Mic Overdub Recorder & Native WAV Uploader
  // ==========================================================================
  function encodePcm16Wav(floatSamples, sampleRate) {
    const numSamples = floatSamples.length;
    const buffer = new ArrayBuffer(44 + numSamples * 2);
    const view = new DataView(buffer);
    const writeStr = (off, s) => { for (let i = 0; i < s.length; i++) view.setUint8(off + i, s.charCodeAt(i)); };
    writeStr(0, 'RIFF');
    view.setUint32(4, 36 + numSamples * 2, true);
    writeStr(8, 'WAVE');
    writeStr(12, 'fmt ');
    view.setUint32(16, 16, true);
    view.setUint16(20, 1, true); // PCM
    view.setUint16(22, 1, true); // Mono
    view.setUint32(24, sampleRate, true);
    view.setUint32(28, sampleRate * 2, true);
    view.setUint16(32, 2, true);
    view.setUint16(34, 16, true);
    writeStr(36, 'data');
    view.setUint32(40, numSamples * 2, true);
    let offset = 44;
    for (let i = 0; i < numSamples; i++, offset += 2) {
      const s = Math.max(-1, Math.min(1, floatSamples[i]));
      view.setInt16(offset, s < 0 ? s * 0x8000 : s * 0x7FFF, true);
    }
    return buffer;
  }

  function setupLiveOverdubChannel() {
    const studio = getStudio();
    if (!studio) return;
    const { State, DOM, announcePoliteStatus } = studio;

    let recCtx = null;
    let recStream = null;
    let recProcessor = null;
    let recChunks = [];
    let isRecording = false;

    const btnRec = document.getElementById('btn-record-live-overdub');
    const inpUpload = document.getElementById('input-live-overdub-wav');
    const statusText = document.getElementById('live-rec-status-text');

    async function uploadLiveWavBuffer(arrayBuf, label) {
      if (!State.activeSongId) {
        DOM.deckStatusMsg.textContent = 'Create or select a song before adding a live overdub recording.';
        return;
      }
      if (statusText) statusText.textContent = '⏳ Uploading 48 kHz live stem...';
      try {
        const res = await fetch(
          `/api/songs/${encodeURIComponent(State.activeSongId)}/versions/${State.activeVersion || 1}/live-recording`,
          {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
              wav_base64: arrayBufferToBase64(arrayBuf),
              normalize: true
            })
          }
        );
        const data = await res.json();
        if (!res.ok || data.error) throw new Error(data.error || `HTTP ${res.status}`);
        const aud = document.querySelector('.stem-audio-element[data-stem="live_recording"]');
        if (aud && data.audio_url) {
          aud.src = `${data.audio_url}?t=${Date.now()}`;
          aud.load();
        }
        const curVer = State.songs[State.activeSongId]?.versions[State.activeVersion || 1];
        if (curVer && data.audio_url) {
          curVer.hasLiveRecording = true;
          if (curVer.audioUrls) curVer.audioUrls.live_recording = data.audio_url;
        }
        if (statusText) {
          statusText.textContent = `✓ ${label} (${(data.duration_secs || 0).toFixed(1)}s • Shared Room & Tape Bus Ready)`;
        }
        DOM.deckStatusMsg.textContent = `✓ Live human recording attached to Channel 9 (${(data.duration_secs || 0).toFixed(1)}s). Click "Bounce Full 9-Ch Mix" to blend into master!`;
        announcePoliteStatus('Live recording uploaded to Channel 9.');
      } catch (err) {
        if (statusText) statusText.textContent = `Error: ${err && err.message ? err.message : err}`;
        DOM.deckStatusMsg.textContent = `Live overdub upload failed: ${err && err.message ? err.message : err}`;
      }
    }

    if (btnRec) {
      btnRec.addEventListener('click', async () => {
        if (!isRecording) {
          if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
            DOM.deckStatusMsg.textContent = 'Browser microphone capture unavailable; use 📂 Upload WAV on Channel 9.';
            return;
          }
          try {
            const micSel = document.getElementById('settings-mic-select');
            const deviceId = (micSel && micSel.value && micSel.value !== 'default') ? micSel.value : undefined;
            recStream = await navigator.mediaDevices.getUserMedia({
              audio: deviceId ? { deviceId: { exact: deviceId }, echoCancellation: false, noiseSuppression: false } : true
            });
            const AudioCtx = window.AudioContext || window.webkitAudioContext;
            recCtx = new AudioCtx({ sampleRate: 48000 });
            const src = recCtx.createMediaStreamSource(recStream);
            recProcessor = recCtx.createScriptProcessor(4096, 1, 1);
            recChunks = [];
            recProcessor.onaudioprocess = ev => {
              if (!isRecording) return;
              recChunks.push(new Float32Array(ev.inputBuffer.getChannelData(0)));
            };
            src.connect(recProcessor);
            recProcessor.connect(recCtx.destination);
            isRecording = true;
            btnRec.classList.add('recording');
            btnRec.setAttribute('aria-pressed', 'true');
            btnRec.textContent = '⏹ Stop & Save';
            if (statusText) statusText.textContent = '🔴 Recording live mic take in sync...';
            // Play backing master softly if idle so user can sing/play in time
            if (DOM.masterAudio && DOM.masterAudio.paused && DOM.masterAudio.src) {
              DOM.masterAudio.play().catch(() => {});
            }
          } catch (err) {
            DOM.deckStatusMsg.textContent = `Microphone permission denied or unavailable: ${err && err.message ? err.message : err}`;
          }
        } else {
          isRecording = false;
          btnRec.classList.remove('recording');
          btnRec.setAttribute('aria-pressed', 'false');
          btnRec.textContent = '⏺ Rec Mic';
          const sr = recCtx ? recCtx.sampleRate : 48000;
          if (recProcessor) { try { recProcessor.disconnect(); } catch (_) {} }
          if (recStream) { recStream.getTracks().forEach(t => t.stop()); }
          if (recCtx) { try { await recCtx.close(); } catch (_) {} }
          const totalLen = recChunks.reduce((acc, c) => acc + c.length, 0);
          if (totalLen > 1000) {
            const merged = new Float32Array(totalLen);
            let off = 0;
            recChunks.forEach(c => { merged.set(c, off); off += c.length; });
            const wavBuf = encodePcm16Wav(merged, sr);
            await uploadLiveWavBuffer(wavBuf, 'Live Mic Take');
          } else if (statusText) {
            statusText.textContent = 'Recording too short — click ⏺ Rec Mic to try again.';
          }
        }
      });
    }

    if (inpUpload) {
      inpUpload.addEventListener('change', async () => {
        const file = inpUpload.files && inpUpload.files[0];
        if (!file) return;
        const buf = await file.arrayBuffer();
        await uploadLiveWavBuffer(buf, file.name);
        inpUpload.value = '';
      });
    }
  }

  // ==========================================================================
  // 5. OpenDJ-Inspired Dual-Deck A/B Mixing, Crossfader, Key Lock, Loops & Cues
  // ==========================================================================
  const djState = {
    ctx: null,
    decks: {
      A: { songId: '', version: 1, bpm: 120, tempoPct: 0, keyLock: true, filter: 0, cues: [null, null, null, null], loopBars: 0, loopStart: 0, kills: {}, bars: [], graph: null },
      B: { songId: '', version: 1, bpm: 120, tempoPct: 0, keyLock: true, filter: 0, cues: [null, null, null, null], loopBars: 0, loopStart: 0, kills: {}, bars: [], graph: null }
    },
    xfader: -1.0,
    curve: 'equal_power',
    masterFx: 0.0,
    delayNode: null,
    delayWet: null
  };

  function ensureDjAudioGraph() {
    const AudioCtx = window.AudioContext || window.webkitAudioContext;
    if (!AudioCtx) return null;
    if (!djState.ctx) {
      djState.ctx = new AudioCtx();
      djState.delayNode = djState.ctx.createDelay(2.0);
      djState.delayNode.delayTime.value = 0.375;
      const fb = djState.ctx.createGain();
      fb.gain.value = 0.42;
      const lp = djState.ctx.createBiquadFilter();
      lp.type = 'lowpass';
      lp.frequency.value = 4200;
      djState.delayWet = djState.ctx.createGain();
      djState.delayWet.gain.value = 0;
      djState.delayNode.connect(lp);
      lp.connect(fb);
      fb.connect(djState.delayNode);
      lp.connect(djState.delayWet);
      djState.delayWet.connect(djState.ctx.destination);
    }
    if (djState.ctx.state === 'suspended') djState.ctx.resume().catch(() => {});

    ['A', 'B'].forEach(id => {
      const deck = djState.decks[id];
      const audio = document.getElementById(`opendj-audio-${id.toLowerCase()}`);
      if (!audio || deck.graph) return;
      try {
        const src = djState.ctx.createMediaElementSource(audio);
        const killBass = djState.ctx.createBiquadFilter();
        killBass.type = 'lowshelf';
        killBass.frequency.value = 210;
        const killVocals = djState.ctx.createBiquadFilter();
        killVocals.type = 'peaking';
        killVocals.frequency.value = 1800;
        killVocals.Q.value = 0.7;
        const killDrums = djState.ctx.createBiquadFilter();
        killDrums.type = 'highshelf';
        killDrums.frequency.value = 4500;
        const killMelodic = djState.ctx.createBiquadFilter();
        killMelodic.type = 'peaking';
        killMelodic.frequency.value = 650;
        killMelodic.Q.value = 0.9;
        const colorFlt = djState.ctx.createBiquadFilter();
        colorFlt.type = 'allpass';
        const gain = djState.ctx.createGain();

        src.connect(killBass);
        killBass.connect(killVocals);
        killVocals.connect(killDrums);
        killDrums.connect(killMelodic);
        killMelodic.connect(colorFlt);
        colorFlt.connect(gain);
        gain.connect(djState.ctx.destination);
        gain.connect(djState.delayNode);
        deck.graph = { src, killBass, killVocals, killDrums, killMelodic, colorFlt, gain };
      } catch (_) {}
    });
    updateDjCrossfader();
    return djState.ctx;
  }

  function updateDjCrossfader() {
    const x = (djState.xfader + 1) * 0.5; // 0 = full A, 1 = full B
    let gA = 1, gB = 1;
    if (djState.curve === 'linear') {
      gA = 1 - x;
      gB = x;
    } else if (djState.curve === 'cut') {
      gA = x > 0.92 ? (1 - x) / 0.08 : 1;
      gB = x < 0.08 ? x / 0.08 : 1;
    } else {
      gA = Math.cos(x * Math.PI * 0.5);
      gB = Math.sin(x * Math.PI * 0.5);
    }
    const lbl = document.getElementById('val-opendj-xfader');
    if (lbl) {
      lbl.textContent = x < 0.05 ? 'Deck A' : (x > 0.95 ? 'Deck B' : `A ${Math.round(gA * 100)}% / B ${Math.round(gB * 100)}%`);
    }
    ['A', 'B'].forEach(id => {
      const g = id === 'A' ? gA : gB;
      const deck = djState.decks[id];
      const audio = document.getElementById(`opendj-audio-${id.toLowerCase()}`);
      if (deck.graph && djState.ctx) {
        deck.graph.gain.gain.setTargetAtTime(g, djState.ctx.currentTime, 0.015);
      } else if (audio) {
        audio.volume = Math.max(0, Math.min(1, g));
      }
    });
    if (djState.delayWet && djState.ctx) {
      djState.delayWet.gain.setTargetAtTime(djState.masterFx, djState.ctx.currentTime, 0.02);
    }
  }

  function applyDeckParams(id) {
    const deck = djState.decks[id];
    const audio = document.getElementById(`opendj-audio-${id.toLowerCase()}`);
    if (audio) {
      const rate = Math.max(0.5, Math.min(1.5, 1 + deck.tempoPct / 100));
      audio.playbackRate = rate;
      if ('preservesPitch' in audio) audio.preservesPitch = deck.keyLock;
      if ('mozPreservesPitch' in audio) audio.mozPreservesPitch = deck.keyLock;
      if ('webkitPreservesPitch' in audio) audio.webkitPreservesPitch = deck.keyLock;
    }
    const bpmEl = document.getElementById(`opendj-bpm-${id.toLowerCase()}`);
    if (bpmEl) {
      const effBpm = (deck.bpm || 120) * (1 + deck.tempoPct / 100);
      bpmEl.textContent = `${effBpm.toFixed(1)} BPM`;
    }
    if (deck.graph && djState.ctx) {
      const t = djState.ctx.currentTime;
      deck.graph.killBass.gain.setTargetAtTime(deck.kills.bass ? -28 : 0, t, 0.015);
      deck.graph.killVocals.gain.setTargetAtTime(deck.kills.vocals ? -24 : 0, t, 0.015);
      deck.graph.killDrums.gain.setTargetAtTime(deck.kills.drums ? -26 : 0, t, 0.015);
      deck.graph.killMelodic.gain.setTargetAtTime(deck.kills.melodic ? -24 : 0, t, 0.015);

      const fv = deck.filter;
      if (Math.abs(fv) < 0.02) {
        deck.graph.colorFlt.type = 'allpass';
      } else if (fv < 0) {
        deck.graph.colorFlt.type = 'lowpass';
        deck.graph.colorFlt.frequency.setTargetAtTime(18000 * Math.pow(160 / 18000, Math.abs(fv)), t, 0.02);
        deck.graph.colorFlt.Q.setTargetAtTime(1.4 + Math.abs(fv) * 2.5, t, 0.02);
      } else {
        deck.graph.colorFlt.type = 'highpass';
        deck.graph.colorFlt.frequency.setTargetAtTime(35 * Math.pow(5500 / 35, fv), t, 0.02);
        deck.graph.colorFlt.Q.setTargetAtTime(1.4 + fv * 2.5, t, 0.02);
      }
    }
  }

  async function loadTrackIntoDeck(id, songId, versionNum) {
    const studio = getStudio();
    if (!studio || !songId) return;
    const song = studio.State.songs[songId];
    const ver = song && song.versions[versionNum];
    const deck = djState.decks[id];
    deck.songId = songId;
    deck.version = versionNum;
    deck.bpm = (ver && ver.bpm) ? ver.bpm : 120;
    deck.cues = [null, null, null, null];
    deck.loopBars = 0;

    const audio = document.getElementById(`opendj-audio-${id.toLowerCase()}`);
    if (audio) {
      audio.pause();
      audio.src = `/api/songs/${encodeURIComponent(songId)}/versions/${versionNum}/audio/final_master?t=${Date.now()}`;
      audio.load();
    }
    applyDeckParams(id);

    // Fetch real 3-band OpenDJ stem-colored waveform
    try {
      const res = await fetch(`/api/songs/${encodeURIComponent(songId)}/versions/${versionNum}/waveform/final_master?bars=140`);
      if (res.ok) {
        const wf = await res.json();
        deck.bars = wf.bars || [];
        const canvas = document.getElementById(`opendj-wave-${id.toLowerCase()}`);
        studio.drawColoredWaveformToCanvas(canvas, deck.bars, 0);
      }
    } catch (_) {}
  }

  function populateOpenDjTrackSelectors() {
    const studio = getStudio();
    if (!studio) return;
    const options = [];
    Object.values(studio.State.songs || {}).forEach(song => {
      Object.keys(song.versions || {}).sort((a, b) => Number(a) - Number(b)).forEach(v => {
        const ver = song.versions[v];
        options.push({
          value: `${song.id}::${v}`,
          label: `${song.title} (v${v} • ${ver.bpm || 100} BPM)`
        });
      });
    });

    ['A', 'B'].forEach(id => {
      const sel = document.getElementById(`opendj-select-${id.toLowerCase()}`);
      if (!sel) return;
      const prev = sel.value;
      sel.textContent = '';
      options.forEach(opt => {
        const o = document.createElement('option');
        o.value = opt.value;
        o.textContent = opt.label;
        sel.appendChild(o);
      });
      if (prev && options.some(o => o.value === prev)) {
        sel.value = prev;
      } else if (options.length > 0) {
        sel.value = id === 'A' ? options[0].value : options[Math.min(1, options.length - 1)].value;
      }
    });
  }

  function setupOpenDjConsole() {
    const studio = getStudio();
    if (!studio) return;

    // Collapsible drawer toggle
    const toggleBtn = document.getElementById('toggle-opendj-btn');
    const drawerBody = document.getElementById('opendj-drawer-body');
    if (toggleBtn && drawerBody) {
      toggleBtn.addEventListener('click', () => {
        const collapsed = drawerBody.classList.toggle('collapsed');
        toggleBtn.setAttribute('aria-expanded', collapsed ? 'false' : 'true');
        const ic = toggleBtn.querySelector('.toggle-icon');
        if (ic) ic.textContent = collapsed ? '▸' : '▾';
        if (!collapsed) populateOpenDjTrackSelectors();
      });
    }

    ['A', 'B'].forEach(id => {
      const low = id.toLowerCase();
      const sel = document.getElementById(`opendj-select-${low}`);
      const audio = document.getElementById(`opendj-audio-${low}`);
      const canvas = document.getElementById(`opendj-wave-${low}`);
      const timeEl = document.getElementById(`opendj-time-${low}`);
      const tempoInp = document.getElementById(`opendj-tempo-${low}`);
      const tempoVal = document.getElementById(`val-opendj-tempo-${low}`);
      const filterInp = document.getElementById(`opendj-filter-${low}`);
      const filterVal = document.getElementById(`val-opendj-filter-${low}`);

      if (sel) {
        sel.addEventListener('change', () => {
          const [sid, v] = (sel.value || '').split('::');
          if (sid) loadTrackIntoDeck(id, sid, parseInt(v || '1', 10));
        });
      }

      if (canvas && audio) {
        canvas.addEventListener('click', e => {
          const rect = canvas.getBoundingClientRect();
          const pct = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
          if (audio.duration) audio.currentTime = pct * audio.duration;
          studio.drawColoredWaveformToCanvas(canvas, djState.decks[id].bars, pct);
        });
      }

      if (audio) {
        audio.addEventListener('timeupdate', () => {
          const deck = djState.decks[id];
          if (deck.loopBars > 0 && deck.bpm > 0) {
            const loopLen = (deck.loopBars * 4 * 60) / deck.bpm;
            if (audio.currentTime >= deck.loopStart + loopLen) {
              audio.currentTime = deck.loopStart;
            }
          }
          if (audio.duration) {
            const pct = audio.currentTime / audio.duration;
            studio.drawColoredWaveformToCanvas(canvas, deck.bars, pct);
            if (timeEl) {
              const m = Math.floor(audio.currentTime / 60);
              const s = Math.floor(audio.currentTime % 60);
              timeEl.textContent = `${m < 10 ? '0' : ''}${m}:${s < 10 ? '0' : ''}${s}`;
            }
          }
        });
      }

      if (tempoInp) {
        tempoInp.addEventListener('input', () => {
          const pct = parseFloat(tempoInp.value);
          djState.decks[id].tempoPct = pct;
          const txt = `${pct >= 0 ? '+' : ''}${pct.toFixed(1)}%`;
          if (tempoVal) tempoVal.textContent = txt;
          setSliderA11y(tempoInp, txt);
          applyDeckParams(id);
        });
      }

      if (filterInp) {
        filterInp.addEventListener('input', () => {
          const fv = parseFloat(filterInp.value);
          djState.decks[id].filter = fv;
          const txt = formatColorFx(fv);
          if (filterVal) filterVal.textContent = txt;
          setSliderA11y(filterInp, txt);
          ensureDjAudioGraph();
          applyDeckParams(id);
        });
      }
    });

    document.querySelectorAll('.opendj-play-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        const id = btn.dataset.deck;
        const audio = document.getElementById(`opendj-audio-${id.toLowerCase()}`);
        if (!audio) return;
        ensureDjAudioGraph();
        if (!audio.getAttribute('src')) {
          const sel = document.getElementById(`opendj-select-${id.toLowerCase()}`);
          if (sel && sel.value) {
            const [sid, v] = sel.value.split('::');
            loadTrackIntoDeck(id, sid, parseInt(v || '1', 10)).then(() => {
              audio.play().catch(() => {});
              btn.textContent = `⏸ Pause ${id}`;
            });
            return;
          }
        }
        if (audio.paused) {
          audio.play().then(() => { btn.textContent = `⏸ Pause ${id}`; }).catch(() => {});
        } else {
          audio.pause();
          btn.textContent = `▶ Play ${id}`;
        }
      });
    });

    document.querySelectorAll('.opendj-sync-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        const id = btn.dataset.deck;
        const other = id === 'A' ? 'B' : 'A';
        const dSelf = djState.decks[id];
        const dOther = djState.decks[other];
        const targetBpm = (dOther.bpm || 120) * (1 + dOther.tempoPct / 100);
        const pct = Math.max(-16, Math.min(16, ((targetBpm / (dSelf.bpm || 120)) - 1) * 100));
        dSelf.tempoPct = pct;
        const inp = document.getElementById(`opendj-tempo-${id.toLowerCase()}`);
        const valEl = document.getElementById(`val-opendj-tempo-${id.toLowerCase()}`);
        if (inp) inp.value = String(pct.toFixed(1));
        if (valEl) valEl.textContent = `${pct >= 0 ? '+' : ''}${pct.toFixed(1)}%`;
        applyDeckParams(id);
        const st = document.getElementById('opendj-status');
        if (st) st.textContent = `⚡ Synced Deck ${id} to Deck ${other} (${targetBpm.toFixed(1)} BPM)!`;
      });
    });

    document.querySelectorAll('.opendj-keylock-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        const id = btn.dataset.deck;
        const next = !djState.decks[id].keyLock;
        djState.decks[id].keyLock = next;
        btn.classList.toggle('active', next);
        btn.setAttribute('aria-pressed', next ? 'true' : 'false');
        applyDeckParams(id);
      });
    });

    document.querySelectorAll('.opendj-cue-pad').forEach(btn => {
      btn.addEventListener('click', () => {
        const id = btn.dataset.deck;
        const idx = parseInt(btn.dataset.cue, 10);
        const audio = document.getElementById(`opendj-audio-${id.toLowerCase()}`);
        if (!audio) return;
        const cues = djState.decks[id].cues;
        if (cues[idx] === null) {
          cues[idx] = audio.currentTime || 0;
          btn.classList.add('set');
          btn.textContent = `Cue ${idx + 1} (${cues[idx].toFixed(1)}s)`;
        } else {
          audio.currentTime = cues[idx];
          ensureDjAudioGraph();
          if (audio.paused) audio.play().catch(() => {});
        }
      });
    });

    document.querySelectorAll('.opendj-cue-clear').forEach(btn => {
      btn.addEventListener('click', () => {
        const id = btn.dataset.deck;
        djState.decks[id].cues = [null, null, null, null];
        document.querySelectorAll(`.opendj-cue-pad[data-deck="${id}"]`).forEach((p, idx) => {
          p.classList.remove('set');
          p.textContent = `Cue ${idx + 1}`;
        });
      });
    });

    document.querySelectorAll('.opendj-loop-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        const id = btn.dataset.deck;
        const bars = parseFloat(btn.dataset.bars);
        const audio = document.getElementById(`opendj-audio-${id.toLowerCase()}`);
        djState.decks[id].loopBars = bars;
        djState.decks[id].loopStart = audio ? audio.currentTime : 0;
        document.querySelectorAll(`.opendj-loop-btn[data-deck="${id}"]`).forEach(b => {
          b.classList.toggle('active', b === btn);
        });
      });
    });

    document.querySelectorAll('.opendj-kill-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        const id = btn.dataset.deck;
        const kind = btn.dataset.kill;
        const next = !djState.decks[id].kills[kind];
        djState.decks[id].kills[kind] = next;
        btn.setAttribute('aria-pressed', next ? 'true' : 'false');
        ensureDjAudioGraph();
        applyDeckParams(id);
      });
    });

    const xf = document.getElementById('opendj-crossfader');
    if (xf) {
      xf.addEventListener('input', () => {
        djState.xfader = parseFloat(xf.value);
        ensureDjAudioGraph();
        updateDjCrossfader();
      });
    }

    const curveSel = document.getElementById('opendj-xfader-curve');
    if (curveSel) {
      curveSel.addEventListener('change', () => {
        djState.curve = curveSel.value;
        if (studio.State.masterBus) studio.State.masterBus.crossfader_curve = curveSel.value;
        updateDjCrossfader();
      });
    }

    const mfx = document.getElementById('opendj-master-fx');
    const mfxVal = document.getElementById('val-opendj-master-fx');
    if (mfx) {
      mfx.addEventListener('input', () => {
        djState.masterFx = parseFloat(mfx.value);
        if (mfxVal) mfxVal.textContent = `${Math.round(djState.masterFx * 100)}%`;
        ensureDjAudioGraph();
        updateDjCrossfader();
      });
    }

    const btnLoadAb = document.getElementById('btn-opendj-load-ab');
    if (btnLoadAb) {
      btnLoadAb.addEventListener('click', async () => {
        const sid = studio.State.activeSongId;
        const song = studio.State.songs[sid];
        if (!sid || !song) return;
        const vers = Object.keys(song.versions || {}).map(Number).sort((a, b) => a - b);
        const vA = vers[0] || 1;
        const vB = vers[vers.length - 1] || vA;
        populateOpenDjTrackSelectors();
        const selA = document.getElementById('opendj-select-a');
        const selB = document.getElementById('opendj-select-b');
        if (selA) selA.value = `${sid}::${vA}`;
        if (selB) selB.value = `${sid}::${vB}`;
        await Promise.all([
          loadTrackIntoDeck('A', sid, vA),
          loadTrackIntoDeck('B', sid, vB)
        ]);
        const st = document.getElementById('opendj-status');
        if (st) st.textContent = `Loaded "${song.title}" v${vA} on Deck A vs v${vB} on Deck B for instant A/B comparison!`;
      });
    }
  }

  // Public lifecycle hook called by app.js on switchVersion
  window.MusicFusionProMixer = {
    onVersionChanged(songId, versionNum, verObj) {
      if (verObj && verObj.stemMix) {
        syncProControlsFromState(verObj.stemMix);
      }
      populateOpenDjTrackSelectors();
    }
  };

  function bootProMixer() {
    if (!getStudio()) {
      setTimeout(bootProMixer, 40);
      return;
    }
    enhanceChannelStrips();
    bindVocalAndMasterConsoles();
    setupSeparationAndAutoMix();
    setupLiveOverdubChannel();
    setupOpenDjConsole();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', bootProMixer);
  } else {
    bootProMixer();
  }
})();
