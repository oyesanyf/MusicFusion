//! Natural-language music prompt parser (`PromptMusicIntent`).
//!
//! Deterministically extracts musical intent (genre, BPM, musical key/mode,
//! vocal archetype, instrumental-only flag, instrumentation, mood, and initial
//! studio mixer / mastering hints) from any free-form English prompt in < 1 ms
//! with zero external API dependencies.

use serde::{Deserialize, Serialize};

use crate::genre::{GenrePreset, GenreTaxonomy};
use crate::schema::StemMixConfig;

/// Structured musical intent extracted from a natural-language user prompt.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PromptMusicIntent {
    /// Matched genre preset name (None if prompt gave no recognizable genre cue)
    pub detected_genre: Option<String>,
    /// Explicit BPM parsed from prompt (e.g. "128 BPM", "tempo 95")
    pub explicit_bpm: Option<u32>,
    /// Suggested BPM combining explicit BPM, tempo feel words ("slow", "upbeat"), and genre default
    pub resolved_bpm: u32,
    /// Explicit key signature parsed from prompt (e.g. "F# Minor", "Bb Major")
    pub explicit_key: Option<String>,
    /// Resolved key signature
    pub resolved_key: String,
    /// True if resolved key is minor/modal-minor or prompt asks for dark/melancholic mood
    pub is_minor: bool,
    /// True if prompt requests an instrumental track without vocals
    pub instrumental_only: bool,
    /// Recommended vocal archetype identifier
    pub vocal_archetype: Option<String>,
    /// Mood label inferred from prompt
    pub mood: String,
    /// Explicit instruments mentioned in prompt
    pub requested_instruments: Vec<String>,
    /// Suggested title derived from prompt when user didn't supply one
    pub suggested_title: String,
    /// Pre-tuned studio mixer & mastering configuration matching the prompt
    pub suggested_mix: StemMixConfig,
}

impl PromptMusicIntent {
    /// Parses a free-form natural-language prompt into structured musical intent.
    /// Optional explicit UI overrides (`override_genre`, `override_bpm`, `override_key`)
    /// only take precedence when `Some(...)`.
    pub fn parse(
        prompt: &str,
        override_genre: Option<&str>,
        override_bpm: Option<u32>,
        override_key: Option<&str>,
    ) -> Self {
        let trimmed = prompt.trim();
        let lower = trimmed.to_ascii_lowercase();

        let detected_genre = detect_genre_from_prompt(&lower);
        let genre_query = override_genre
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or(detected_genre.as_deref())
            .unwrap_or(if trimmed.is_empty() { "Modern Pop" } else { trimmed });
        let preset: GenrePreset = GenreTaxonomy::find_or_create(genre_query);

        let explicit_bpm = parse_bpm_from_text(&lower);
        let resolved_bpm = if let Some(b) = override_bpm {
            b.clamp(40, 220)
        } else if let Some(b) = explicit_bpm {
            b.clamp(40, 220)
        } else {
            adjust_bpm_for_feel(&lower, &preset)
        };

        let explicit_key = parse_key_from_text(trimmed);
        let resolved_key = if let Some(k) = override_key.map(str::trim).filter(|s| !s.is_empty()) {
            k.to_string()
        } else if let Some(ref k) = explicit_key {
            k.clone()
        } else {
            adjust_key_for_mood(&lower, &preset.default_key)
        };

        let is_minor = resolved_key.to_ascii_lowercase().contains("minor")
            || resolved_key.to_ascii_lowercase().contains("dorian")
            || resolved_key.to_ascii_lowercase().contains("phrygian")
            || resolved_key.to_ascii_lowercase().contains("blues");

        let instrumental_only = detect_instrumental_only(&lower);
        let vocal_archetype = if instrumental_only {
            None
        } else {
            detect_vocal_archetype(&lower, &preset)
        };
        let mood = detect_mood(&lower, is_minor);
        let requested_instruments = detect_instruments(&lower);
        let suggested_title = derive_title_from_prompt(trimmed, &preset.name, &mood);

        let mut suggested_mix = preset.stem_mix.clone();
        tune_mix_from_prompt(
            &mut suggested_mix,
            &lower,
            &preset,
            instrumental_only,
            vocal_archetype.as_deref(),
        );

        Self {
            detected_genre: detected_genre.or_else(|| Some(preset.name.clone())),
            explicit_bpm,
            resolved_bpm,
            explicit_key,
            resolved_key,
            is_minor,
            instrumental_only,
            vocal_archetype,
            mood,
            requested_instruments,
            suggested_title,
            suggested_mix,
        }
    }
}

/// Detects the most specific genre keyword in natural language text.
pub fn detect_genre_from_prompt(lower: &str) -> Option<String> {
    let rules: &[(&[&str], &str)] = &[
        (&["amapiano", "log drum", "kwaito"], "South African Amapiano"),
        (&["afrobeats", "afrobeat", "afro-pop", "afropop", "afro fusion", "afro-fusion"], "Modern Afrobeats Hit"),
        (&["highlife", "palm-wine", "palm wine"], "Classic Highlife"),
        (&["reggae", "roots reggae", "dub", "rocksteady", "nyabinghi", "one drop", "one-drop", "jamaican", "skank"], "1977 Roots Reggae Anthem"),
        (&["trap", "drill", "808 slide", "dark trap"], "Modern 808 Trap"),
        (&["boom-bap", "boom bap", "hip-hop", "hip hop", "hiphop", "lo-fi", "lofi", "rap beat", "rap"], "90s Golden Era Boom-Bap"),
        (&["heavy metal", "thrash metal", "metalcore", "symphonic metal", "double kick", "metal"], "Symphonic Heavy Metal"),
        (&["psychedelic rock", "classic rock", "stadium rock", "alt rock", "indie rock", "punk rock", "rock"], "1970s Stadium Psychedelic Rock"),
        (&["blues", "delta blues", "chicago blues", "blues rock"], "Delta & Electric Blues"),
        (&["bossa nova", "bossa"], "Bossa Nova"),
        (&["salsa", "latin", "reggaeton", "clave", "montuno"], "Latin Salsa"),
        (&["gospel", "worship", "praise", "spirituals", "mass choir"], "Uplifting Gospel Anthem"),
        (&["neo-soul", "motown", "r&b", "rnb", "soulful r&b", "soul"], "Classic Soul & R&B"),
        (&["bebop", "modal jazz", "smooth jazz", "jazz", "swing", "sax quartet"], "Modal Jazz & Bebop"),
        (&["cinematic", "orchestral", "film score", "symphonic", "soundtrack", "trailer", "classical", "epic score"], "Epic Cinematic Orchestral Score"),
        (&["house", "techno", "edm", "trance", "dancefloor", "club", "deep house", "drum and bass", "dnb", "electronic"], "Club House & EDM"),
        (&["synthpop", "synth-pop", "synthwave", "electropop", "dance-pop", "pop", "indie pop"], "Global Radio Pop Hit"),
        (&["country", "americana", "folk", "acoustic ballad", "singer-songwriter", "bluegrass"], "Americana & Country"),
        (&["arabic", "maqam", "middle eastern", "oud", "hijaz"], "Arabic Maqam Fusion"),
        (&["ambient", "chillout", "chillwave", "meditation", "soundscape", "downtempo"], "Ambient Chillout"),
    ];

    for (keywords, genre_name) in rules {
        if keywords.iter().any(|kw| contains_phrase(lower, kw)) {
            return Some((*genre_name).to_string());
        }
    }
    None
}

fn contains_phrase(haystack: &str, needle: &str) -> bool {
    if let Some(pos) = haystack.find(needle) {
        let before_ok = pos == 0
            || !haystack[..pos]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric());
        let after_idx = pos + needle.len();
        let after_ok = after_idx >= haystack.len()
            || !haystack[after_idx..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
        // Check subsequent occurrences in case first match was inside another word
        if after_idx < haystack.len() {
            return contains_phrase(&haystack[pos + 1..], needle);
        }
    }
    false
}

/// Parses explicit BPM from phrases like "128 BPM", "bpm: 94", "tempo 110", "at 76 bpm".
pub fn parse_bpm_from_text(lower: &str) -> Option<u32> {
    let tokens: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '.')
        .filter(|s| !s.is_empty())
        .collect();

    for i in 0..tokens.len() {
        let tok = tokens[i];
        // Compact form like "128bpm"
        if let Some(num_str) = tok.strip_suffix("bpm") {
            if let Ok(val) = num_str.parse::<f32>() {
                let b = val.round() as u32;
                if (40..=220).contains(&b) {
                    return Some(b);
                }
            }
        }
        if tok == "bpm" || tok == "beats" {
            if i > 0 {
                if let Ok(val) = tokens[i - 1].parse::<f32>() {
                    let b = val.round() as u32;
                    if (40..=220).contains(&b) {
                        return Some(b);
                    }
                }
            }
            if i + 1 < tokens.len() {
                if let Ok(val) = tokens[i + 1].parse::<f32>() {
                    let b = val.round() as u32;
                    if (40..=220).contains(&b) {
                        return Some(b);
                    }
                }
            }
        }
        if tok == "tempo" && i + 1 < tokens.len() {
            let next_idx = if tokens[i + 1] == "of" || tokens[i + 1] == "at" {
                i + 2
            } else {
                i + 1
            };
            if next_idx < tokens.len() {
                if let Ok(val) = tokens[next_idx].parse::<f32>() {
                    let b = val.round() as u32;
                    if (40..=220).contains(&b) {
                        return Some(b);
                    }
                }
            }
        }
    }
    None
}

/// Parses explicit musical key signatures like "in F# minor", "key of Bb major", "D minor", "C#m".
pub fn parse_key_from_text(raw: &str) -> Option<String> {
    let tokens: Vec<&str> = raw
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '.' | '(' | ')' | '[' | ']' | ':' | '"'))
        .filter(|s| !s.is_empty())
        .collect();

    for i in 0..tokens.len() {
        let tok = tokens[i];
        // Pattern 1: "<Note> <major|minor|maj|min|dorian|mixolydian|blues>"
        if i + 1 < tokens.len() {
            let qual_low = tokens[i + 1].to_ascii_lowercase();
            let normalized_qual = match qual_low.as_str() {
                "major" | "maj" | "ionian" => Some("Major"),
                "minor" | "min" | "aeolian" => Some("Minor"),
                "dorian" => Some("Minor"),
                "mixolydian" => Some("Major"),
                "blues" => Some("Blues"),
                _ => None,
            };
            if let Some(q) = normalized_qual {
                if let Some(note) = normalize_note_name(tok, true) {
                    return Some(format!("{} {}", note, q));
                }
            }
        }

        // Pattern 2: compact chord/key token preceded by "in" or "key" (e.g. "in F#m", "key of Cm")
        let preceded_by_key_cue = (i >= 1 && matches!(tokens[i - 1].to_ascii_lowercase().as_str(), "in" | "key"))
            || (i >= 2 && tokens[i - 2].eq_ignore_ascii_case("key") && tokens[i - 1].eq_ignore_ascii_case("of"));
        if preceded_by_key_cue {
            if let Some(stripped) = tok.strip_suffix('m') {
                if !stripped.is_empty() {
                    if let Some(note) = normalize_note_name(stripped, false) {
                        return Some(format!("{} Minor", note));
                    }
                }
            }
            if let Some(note) = normalize_note_name(tok, false) {
                // Only accept single-letter "A" if uppercase in prompt (avoid "in a song")
                if note.len() > 1 || tok.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                    return Some(format!("{} Major", note));
                }
            }
        }
    }
    None
}

fn normalize_note_name(tok: &str, allow_lowercase_single: bool) -> Option<&'static str> {
    let bytes = tok.as_bytes();
    if bytes.is_empty() || bytes.len() > 2 {
        return None;
    }
    let letter = bytes[0] as char;
    if !matches!(letter, 'A'..='G' | 'a'..='g') {
        return None;
    }
    if bytes.len() == 1 && !allow_lowercase_single && letter.is_ascii_lowercase() {
        return None;
    }
    let acc = if bytes.len() == 2 { Some(bytes[1] as char) } else { None };
    match (letter.to_ascii_uppercase(), acc) {
        ('A', None) => Some("A"),
        ('A', Some('#')) => Some("A#"),
        ('A', Some('b') | Some('B')) => Some("Ab"),
        ('B', None) => Some("B"),
        ('B', Some('b') | Some('B')) => Some("Bb"),
        ('C', None) => Some("C"),
        ('C', Some('#')) => Some("C#"),
        ('C', Some('b') | Some('B')) => Some("B"),
        ('D', None) => Some("D"),
        ('D', Some('#')) => Some("D#"),
        ('D', Some('b') | Some('B')) => Some("Db"),
        ('E', None) => Some("E"),
        ('E', Some('b') | Some('B')) => Some("Eb"),
        ('F', None) => Some("F"),
        ('F', Some('#')) => Some("F#"),
        ('G', None) => Some("G"),
        ('G', Some('#')) => Some("G#"),
        ('G', Some('b') | Some('B')) => Some("Gb"),
        _ => None,
    }
}

fn adjust_bpm_for_feel(lower: &str, preset: &GenrePreset) -> u32 {
    let (lo, hi) = preset.bpm_range;
    let base = preset.default_bpm;
    if lower.contains("very slow") || lower.contains("ballad") || lower.contains("downtempo") {
        (base.saturating_sub(12)).clamp(lo.saturating_sub(10).max(52), hi)
    } else if lower.contains("slow") || lower.contains("laid-back") || lower.contains("laid back") || lower.contains("chill") {
        (base.saturating_sub(6)).clamp(lo, hi)
    } else if lower.contains("fast") || lower.contains("high-energy") || lower.contains("high energy") || lower.contains("intense") {
        (base + 10).clamp(lo, (hi + 10).min(200))
    } else if lower.contains("upbeat") || lower.contains("energetic") || lower.contains("driving") {
        (base + 5).clamp(lo, hi)
    } else {
        base
    }
}

fn adjust_key_for_mood(lower: &str, default_key: &str) -> String {
    let wants_minor = lower.contains("melancholic")
        || lower.contains("sad")
        || lower.contains("dark")
        || lower.contains("moody")
        || lower.contains("haunting")
        || lower.contains("emotional");
    let wants_major = lower.contains("uplifting")
        || lower.contains("happy")
        || lower.contains("joyful")
        || lower.contains("sunny")
        || lower.contains("bright");

    if wants_minor && default_key.contains("Major") {
        default_key.replace("Major", "Minor")
    } else if wants_major && default_key.contains("Minor") {
        default_key.replace("Minor", "Major")
    } else {
        default_key.to_string()
    }
}

fn detect_instrumental_only(lower: &str) -> bool {
    lower.contains("instrumental only")
        || lower.contains("pure instrumental")
        || lower.contains("no vocals")
        || lower.contains("without vocals")
        || lower.contains("no singing")
        || lower.contains("karaoke")
        || lower.contains("beat only")
        || (contains_phrase(lower, "instrumental") && !lower.contains("vocal") && !lower.contains("sing"))
}

fn detect_vocal_archetype(lower: &str, preset: &GenrePreset) -> Option<String> {
    if lower.contains("female") || lower.contains("soprano") || lower.contains("alto") || lower.contains("dreamy vocal") || lower.contains("airy vocal") {
        return Some("soulful_rnb_soprano".to_string());
    }
    if lower.contains("choir") || lower.contains("operatic") || lower.contains("opera") || lower.contains("gospel") {
        return Some("operatic_choral".to_string());
    }
    if lower.contains("rap") || lower.contains("hip-hop") || lower.contains("hip hop") || lower.contains("trap") || lower.contains("drill") || lower.contains("mc ") {
        return Some("rap_cadence".to_string());
    }
    if lower.contains("gritty") || lower.contains("rock vocal") || lower.contains("metal") || lower.contains("baritone") || lower.contains("gravelly") {
        return Some("gritty_rock_baritone".to_string());
    }
    if lower.contains("crooner") || lower.contains("intimate") || lower.contains("jazz vocal") || lower.contains("folk") || lower.contains("acoustic") || lower.contains("warm vocal") {
        return Some("warm_acoustic_crooner".to_string());
    }
    if lower.contains("jamaican") || lower.contains("reggae") || lower.contains("raspy tenor") || lower.contains("dub") {
        return Some("jamaican_tenor".to_string());
    }

    let g = preset.name.to_ascii_lowercase();
    if g.contains("reggae") {
        Some("jamaican_tenor".to_string())
    } else if g.contains("pop") || g.contains("r&b") || g.contains("soul") || g.contains("house") || g.contains("edm") || g.contains("afrobeats") {
        Some("soulful_rnb_soprano".to_string())
    } else if g.contains("rock") || g.contains("metal") || g.contains("blues") {
        Some("gritty_rock_baritone".to_string())
    } else if g.contains("jazz") || g.contains("bossa") || g.contains("country") || g.contains("ambient") {
        Some("warm_acoustic_crooner".to_string())
    } else if g.contains("gospel") || g.contains("cinematic") || g.contains("orchestral") {
        Some("operatic_choral".to_string())
    } else if g.contains("boom-bap") || g.contains("trap") {
        Some("rap_cadence".to_string())
    } else {
        Some("soulful_rnb_soprano".to_string())
    }
}

fn detect_mood(lower: &str, is_minor: bool) -> String {
    if lower.contains("uplifting") || lower.contains("joyful") || lower.contains("happy") || lower.contains("celebrat") {
        "Uplifting".to_string()
    } else if lower.contains("dreamy") || lower.contains("ethereal") || lower.contains("lush") || lower.contains("floating") {
        "Dreamy".to_string()
    } else if lower.contains("dark") || lower.contains("brooding") || lower.contains("aggressive") || lower.contains("heavy") {
        "Dark & Intense".to_string()
    } else if lower.contains("melancholic") || lower.contains("sad") || lower.contains("nostalgic") || lower.contains("heartbreak") {
        "Melancholic".to_string()
    } else if lower.contains("chill") || lower.contains("late-night") || lower.contains("midnight") || lower.contains("relaxed") {
        "Late-Night Chill".to_string()
    } else if lower.contains("spiritual") || lower.contains("peace") || lower.contains("love") || lower.contains("compassion") {
        "Spiritual & Warm".to_string()
    } else if lower.contains("energetic") || lower.contains("anthem") || lower.contains("upbeat") || lower.contains("club") {
        "Energetic Anthem".to_string()
    } else if is_minor {
        "Atmospheric".to_string()
    } else {
        "Radiant".to_string()
    }
}

fn detect_instruments(lower: &str) -> Vec<String> {
    let candidates = [
        ("piano", "piano"),
        ("rhodes", "rhodes"),
        ("organ", "organ"),
        ("synth", "synth"),
        ("arpeggio", "synth_arp"),
        ("pad", "synth_pad"),
        ("acoustic guitar", "acoustic_guitar"),
        ("electric guitar", "electric_guitar"),
        ("guitar", "guitar"),
        ("808", "808_bass"),
        ("sub bass", "sub_bass"),
        ("upright bass", "upright_bass"),
        ("bass", "bass"),
        ("brass", "brass"),
        ("horn", "brass"),
        ("sax", "saxophone"),
        ("strings", "strings"),
        ("violin", "strings"),
        ("choir", "choir"),
        ("log drum", "log_drum"),
    ];
    let mut found = Vec::new();
    for (kw, tag) in candidates {
        if lower.contains(kw) && !found.iter().any(|x| x == tag) {
            found.push(tag.to_string());
        }
    }
    found
}

fn derive_title_from_prompt(prompt: &str, genre_name: &str, mood: &str) -> String {
    // If prompt contains quoted title e.g. `"Midnight Rain"`, extract it
    if let Some(first_q) = prompt.find('"') {
        if let Some(rel_end) = prompt[first_q + 1..].find('"') {
            let quoted = prompt[first_q + 1..first_q + 1 + rel_end].trim();
            if quoted.len() >= 2 && quoted.len() <= 64 {
                return quoted.to_string();
            }
        }
    }
    if prompt.is_empty() {
        return format!("{} Studio Session", genre_name);
    }
    // Extract 3-5 evocative content words from the prompt
    let stop: &[&str] = &[
        "make", "create", "generate", "write", "produce", "song", "track", "music", "with",
        "and", "the", "for", "from", "into", "about", "that", "this", "some", "very", "more",
        "bpm", "key", "major", "minor", "style", "sound", "please", "give", "want", "need",
        "vocals", "vocal", "mix", "master", "tempo", "beat", "beats", "using", "only",
    ];
    let words: Vec<String> = prompt
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '\'')
        .filter(|w| w.len() >= 3 && !w.chars().all(|c| c.is_ascii_digit()))
        .filter(|w| !stop.contains(&w.to_ascii_lowercase().as_str()))
        .take(4)
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str().to_ascii_lowercase()),
                None => String::new(),
            }
        })
        .collect();

    if words.len() >= 2 {
        words.join(" ")
    } else {
        format!("{} {}", mood, genre_name)
    }
}

fn tune_mix_from_prompt(
    mix: &mut StemMixConfig,
    lower: &str,
    preset: &GenrePreset,
    instrumental_only: bool,
    vocal_archetype: Option<&str>,
) {
    // Configure vocal sculptor cleanly
    mix.vocal_sculpt.archetype_override = vocal_archetype.map(str::to_string);
    mix.vocal_sculpt.rasp_intensity = mix.vocal_rasp_intensity.clamp(0.0, 1.0);

    if instrumental_only {
        let mut v = mix.resolve_channel("vocals");
        v.mute = true;
        mix.set_channel("vocals", v);
        let mut bh = mix.resolve_channel("backing_harmonies");
        bh.mute = true;
        mix.set_channel("backing_harmonies", bh);
        mix.vocal_sculpt.sidechain_duck_db = 0.0;
    }

    // Apply prompt-driven mixing cues
    if lower.contains("vocals forward") || lower.contains("upfront vocal") || lower.contains("clear vocal") || lower.contains("prominent vocal") {
        let mut v = mix.resolve_channel("vocals");
        v.gain_db = (v.gain_db + 2.0).clamp(-24.0, 6.0);
        v.eq_presence_db = (v.eq_presence_db + 2.0).clamp(-12.0, 12.0);
        mix.set_channel("vocals", v);
        mix.vocal_sculpt.presence_boost_db = (mix.vocal_sculpt.presence_boost_db + 1.8).clamp(-6.0, 10.0);
        mix.vocal_sculpt.sidechain_duck_db = 3.5;
    }
    if lower.contains("heavy bass") || lower.contains("deep bass") || lower.contains("sub bass") || lower.contains("808") {
        let mut b = mix.resolve_channel("bass");
        b.gain_db = (b.gain_db + 2.0).clamp(-24.0, 6.0);
        b.eq_low_db = (b.eq_low_db + 2.5).clamp(-12.0, 12.0);
        mix.set_channel("bass", b);
        mix.sub_bass_boost_db = (mix.sub_bass_boost_db + 1.5).clamp(0.0, 6.0);
    }
    if lower.contains("dub") || lower.contains("echo") || lower.contains("spacious") || lower.contains("dreamy") || lower.contains("lush") {
        mix.tape_echo_wet = (mix.tape_echo_wet + 0.15).clamp(0.0, 0.85);
        for ch_id in ["vocals", "guitar", "keys_synths", "ambience_fx"] {
            let mut ch = mix.resolve_channel(ch_id);
            ch.delay_send = (ch.delay_send + 0.22).clamp(0.0, 0.85);
            ch.reverb_send = (ch.reverb_send + 0.14).clamp(0.0, 0.85);
            mix.set_channel(ch_id, ch);
        }
    }
    if lower.contains("dry") || lower.contains("intimate") || lower.contains("minimal reverb") {
        for ch_id in ["vocals", "drums", "guitar", "keys_synths"] {
            let mut ch = mix.resolve_channel(ch_id);
            ch.reverb_send = (ch.reverb_send * 0.4).clamp(0.0, 0.35);
            ch.delay_send = 0.0;
            mix.set_channel(ch_id, ch);
        }
    }
    if lower.contains("warm") || lower.contains("analog") || lower.contains("vintage") || lower.contains("tape") || lower.contains("lo-fi") || lower.contains("lofi") {
        mix.analog_tape_warmth = (mix.analog_tape_warmth.max(0.75)).clamp(0.0, 1.0);
        mix.master_bus.tape_drive = 0.72;
        mix.master_bus.harsh_tame_db = -1.6;
    }
    if lower.contains("clean") || lower.contains("crisp") || lower.contains("modern") || lower.contains("radio") {
        mix.master_bus.mud_cut_db = -1.8;
        mix.master_bus.air_boost_db = 1.5;
        mix.master_bus.mastering_profile = "ModernPunchyPop".to_string();
    } else if lower.contains("club") || lower.contains("festival") || lower.contains("edm") || lower.contains("amapiano") {
        mix.master_bus.mastering_profile = "ClubEdmSubHeavy".to_string();
        mix.master_bus.target_lufs = -11.5;
    } else if lower.contains("audiophile") || lower.contains("jazz") || lower.contains("acoustic") {
        mix.master_bus.mastering_profile = "AudiophileJazz".to_string();
        mix.master_bus.target_lufs = -15.5;
    } else if lower.contains("cinematic") || lower.contains("orchestral") {
        mix.master_bus.mastering_profile = "CinematicOrchestral".to_string();
        mix.master_bus.target_lufs = -15.0;
    } else {
        let g = preset.name.to_ascii_lowercase();
        if g.contains("reggae") {
            mix.master_bus.mastering_profile = "StuderA800Tape1970s".to_string();
        }
    }

    mix.master_bus.stereo_width = mix.stereo_width.clamp(0.5, 2.0);
    mix.master_bus.target_lufs = mix.target_lufs.clamp(-24.0, -6.0);
    mix.sync_legacy_from_channels();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_synthpop_prompt_extracts_bpm_key_genre_vocal_and_mix() {
        let intent = PromptMusicIntent::parse(
            "Make an upbeat 128 BPM synthpop anthem in F# minor with dreamy female vocals, shimmering arpeggios, heavy bass, and clean modern radio mix",
            None,
            None,
            None,
        );
        assert_eq!(intent.explicit_bpm, Some(128));
        assert_eq!(intent.resolved_bpm, 128);
        assert_eq!(intent.explicit_key.as_deref(), Some("F# Minor"));
        assert_eq!(intent.resolved_key, "F# Minor");
        assert!(intent.is_minor);
        assert!(!intent.instrumental_only);
        assert_eq!(intent.vocal_archetype.as_deref(), Some("soulful_rnb_soprano"));
        assert!(intent.detected_genre.as_deref().unwrap_or("").contains("Pop"));
        assert_eq!(intent.suggested_mix.master_bus.mastering_profile, "ModernPunchyPop");
        assert!(intent.requested_instruments.contains(&"synth".to_string()));
    }

    #[test]
    fn test_parse_instrumental_trap_prompt_mutes_vocals() {
        let intent = PromptMusicIntent::parse(
            "Dark trap beat at 145 bpm in C minor with sliding 808 sub bass, instrumental only",
            None,
            None,
            None,
        );
        assert_eq!(intent.resolved_bpm, 145);
        assert_eq!(intent.resolved_key, "C Minor");
        assert!(intent.instrumental_only);
        assert!(intent.vocal_archetype.is_none());
        assert!(intent.suggested_mix.resolve_channel("vocals").mute);
    }

    #[test]
    fn test_key_parser_ignores_english_article_a() {
        let intent = PromptMusicIntent::parse(
            "Create a chill jazz track with warm piano and upright bass",
            None,
            None,
            None,
        );
        assert_eq!(intent.explicit_key, None);
        assert!(intent.detected_genre.as_deref().unwrap_or("").contains("Jazz"));
    }
}
