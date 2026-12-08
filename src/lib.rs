#![forbid(unsafe_code)]
//! SigmaOS-emoji-font-support — color emoji font detection.
//!
//! Scans fontconfig for emoji-capable fonts (Noto Color Emoji,
//! Twemoji, OpenMoji, Apple Color Emoji), checks coverage of key
//! emoji codepoints, and reports fallback chain health.

use std::path::Path;

/// Known emoji fonts and their fontconfig family names.
pub const EMOJI_FONTS: &[(&str, &str)] = &[
    ("NotoColorEmoji", "Noto Color Emoji"),
    ("NotoEmoji", "Noto Emoji"),
    ("TwemojiMozilla", "Twemoji Mozilla"),
    ("OpenMoji", "OpenMoji"),
    ("AppleColorEmoji", "Apple Color Emoji"),
    ("SegoeUIEmoji", "Segoe UI Emoji"),
    ("NotoSansSymbols2", "Noto Sans Symbols2"),
];

/// Emoji coverage probe codepoints (must be in font).
pub const PROBE_EMOJI: &[(u32, &str)] = &[
    (0x1F600, "grinning face"),
    (0x2764, "heavy black heart"),
    (0x1F4A9, "pile of poo"),
    (0x1F680, "rocket"),
    (0x2615, "hot beverage"),
    (0x1F44D, "thumbs up"),
    (0x2728, "sparkles"),
    (0x1F525, "fire"),
];

#[derive(Debug, Clone)]
pub struct EmojiFont {
    pub family: String,
    pub file: String,
    pub style: String,
    pub known: bool,
}

/// Run fc-list filtered to emoji-capable fonts.
pub fn emoji_fonts() -> Vec<EmojiFont> {
    let out = std::process::Command::new("fc-list")
        .args([":charset=1f600", "file", "family", "style"])
        .output();
    let Ok(o) = out else { return Vec::new() };
    if !o.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&o.stdout);
    let mut fonts = Vec::new();
    for line in text.lines() {
        // "file: family:style"
        let Some((file, rest)) = line.split_once(':') else {
            continue;
        };
        // family:style may contain colons; split on last
        let parts: Vec<&str> = rest.rsplitn(2, ':').collect();
        if parts.len() < 2 {
            continue;
        }
        let style = parts[0];
        let family = parts[1];
        let family_trim = family.trim_end_matches(' ').to_string();
        fonts.push(EmojiFont {
            known: EMOJI_FONTS
                .iter()
                .any(|(_, f)| f.eq_ignore_ascii_case(family_trim.trim())),
            family: family_trim,
            file: file.trim().to_string(),
            style: style.to_string(),
        });
    }
    fonts
}

/// Check specific emoji coverage via fc-match.
pub fn coverage(cps: &[(u32, &str)]) -> Vec<(u32, String, bool)> {
    cps.iter()
        .map(|(cp, _desc)| {
            let ch = char::from_u32(*cp).unwrap_or('\u{FFFD}');
            let out = std::process::Command::new("fc-match")
                .arg(format!("'{}'", ch))
                .arg(":family")
                .output();
            let (font, ok) = match out {
                Ok(o) if o.status.success() => {
                    let f = String::from_utf8_lossy(&o.stdout).trim().to_string();
                    (f, true)
                }
                _ => (String::new(), false),
            };
            (*cp, font, ok)
        })
        .collect()
}

/// Emoji font presence verdict.
pub fn status() -> (bool, Vec<String>) {
    let fonts = emoji_fonts();
    let has_color = fonts.iter().any(|f| f.known);
    let mut notes = Vec::new();
    if fonts.is_empty() {
        notes.push("no emoji-capable fonts found".into());
    } else {
        notes.push(format!("{} emoji font(s) found", fonts.len()));
        for f in fonts.iter().take(5) {
            notes.push(format!("  {} ({})", f.family, f.file));
        }
    }
    (has_color, notes)
}

/// Audit: coverage gaps.
pub fn audit() -> Vec<String> {
    let mut out = Vec::new();
    let cov = coverage(PROBE_EMOJI);
    for (cp, font, ok) in cov {
        if !ok {
            out.push(format!("U+{cp:04X}: fc-match failed"));
        } else if font.to_lowercase().contains("lastresort") || font.is_empty() {
            out.push(format!("U+{cp:04X}: falls back to {font}"));
        }
    }
    out
}

/// Fallback chain from fontconfig config files.
pub fn fallback_chain() -> Vec<String> {
    let mut out = Vec::new();
    for p in ["/etc/fonts/conf.d", "/etc/fonts/fonts.conf"] {
        if Path::new(p).is_dir() {
            if let Ok(rd) = std::fs::read_dir(p) {
                for e in rd.flatten() {
                    let n = e.file_name().to_string_lossy().into_owned();
                    if n.contains("emoji") || n.contains("65-") || n.contains("90-") {
                        out.push(e.path().display().to_string());
                    }
                }
            }
        } else if Path::new(p).exists() {
            out.push(p.to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_list_parse() {
        // test via live fc-list if available
        let fonts = emoji_fonts();
        for f in &fonts {
            assert!(!f.family.is_empty());
        }
    }

    #[test]
    fn status_runs() {
        let (ok, notes) = status();
        let _ = ok;
        assert!(!notes.is_empty());
    }

    #[test]
    fn known_fonts_listed() {
        assert!(EMOJI_FONTS.len() >= 5);
    }
}
