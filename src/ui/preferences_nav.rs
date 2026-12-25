//! Where each Preferences card lives: six categories in the left rail,
//! the pages inside them (icon, name, one-line blurb) and the index the
//! search box reads.
//!
//! WHY (2026-12-25): Preferences was one scrolled page behind three tabs
//! (Behavior, Automation, Links). Finding a setting meant remembering its
//! tab and then scrolling; nothing was searchable. Each card now has one
//! page and one search box reaches every card, the way rustyfiles'
//! settings does (its `settings_nav.rs`). Pure data: `pages_preferences`
//! draws it and places its cards by `Card::key`.

/// One category in the rail.
pub(crate) struct Cat {
    pub name: &'static str,
    pub icon: char,
}

pub(crate) const CATS: [Cat; 6] = [
    Cat { name: "Appearance", icon: '\u{E71A}' },
    Cat { name: "Playback", icon: '\u{E768}' },
    Cat { name: "Desktop", icon: '\u{E7F0}' },
    Cat { name: "Automation", icon: '\u{E76E}' },
    Cat { name: "Advanced settings", icon: '\u{E713}' },
    Cat { name: "About", icon: '\u{E946}' },
];

/// One card on a page: what the search matches ("title" and "desc") and
/// the key `pages_preferences` looks the built card up by.
pub(crate) struct Card {
    pub key: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
}

/// One page inside a category.
pub(crate) struct Page {
    pub id: &'static str,
    /// Index into `CATS`.
    pub cat: usize,
    pub icon: char,
    pub name: &'static str,
    pub blurb: &'static str,
    pub cards: &'static [Card],
}

pub(crate) const PAGES: [Page; 15] = [
    Page {
        id: "theme",
        cat: 0,
        icon: '\u{E71A}',
        name: "Theme",
        blurb: "Accent colour, UI font and text size.",
        cards: &[
            Card { key: "accent", title: "Accent colour", desc: "Brand mark, selection and Apply follow instantly." },
            Card { key: "font", title: "UI font", desc: "Default is Segoe UI Variable Text. Inal Sans loads only when chosen." },
            Card { key: "textsize", title: "Text size", desc: "Scales every label in the studio." },
        ],
    },
    Page {
        id: "motion",
        cat: 0,
        icon: '\u{E9A1}',
        name: "Motion",
        blurb: "Animations and transitions between wallpapers.",
        cards: &[
            Card { key: "animations", title: "Animations", desc: "System follows Windows' Animation effects." },
            Card { key: "transition", title: "Transition", desc: "Fade or a circle reveal between wallpapers. Reveal length is below." },
        ],
    },
    Page {
        id: "performance",
        cat: 1,
        icon: '\u{E9E9}',
        name: "Frame rate, size and memory",
        blurb: "Sets frame rate, render size, waiting frames and picture in one click.",
        cards: &[
            Card { key: "preset", title: "Quality preset", desc: "Sets frame rate, render size, waiting frames and picture in one click." },
            Card { key: "fps", title: "Frame rate", desc: "Limits the frame rate. Uncapped follows the video." },
            Card { key: "render-size", title: "Render size", desc: "Renders smaller than the screen to save GPU and RAM. 100% is full size." },
            Card { key: "battery-fps", title: "Frame rate on battery", desc: "Drops the frame rate when the laptop is unplugged or saving power." },
            Card { key: "governor", title: "Quality governor", desc: "Auto lowers size and frame rate only when the GPU is loaded. Quality keeps full size. Eco favours battery." },
            Card { key: "waiting-frames", title: "Waiting frames (RAM)", desc: "Decoded frames kept ready to show. More is smoother and costs more RAM; 1 can judder." },
            Card { key: "preload", title: "Preload the next wallpaper", desc: "Prepares the next wallpaper while idle, so switching is instant. Off saves RAM." },
            Card { key: "return-memory", title: "Return memory when paused", desc: "Hands memory back as soon as the wallpaper pauses. Off resumes faster." },
            Card { key: "main-display", title: "Only the main display animates", desc: "Other displays get no video at all, which saves their memory. The decoder is shared either way; this skips the extra copies." },
            Card { key: "live-cost", title: "Live cost", desc: "Numbers, charts and what the engine costs right now." },
        ],
    },
    Page {
        id: "lighten",
        cat: 1,
        icon: '\u{E8A7}',
        name: "Lighter copies",
        blurb: "Smaller copies of videos for smoother playback.",
        cards: &[
            Card { key: "lighten", title: "Lighter copies", desc: "Smaller copies of videos for smoother playback." },
        ],
    },
    Page {
        id: "audio",
        cat: 1,
        icon: '\u{E767}',
        name: "Wallpaper audio",
        blurb: "Mutes the wallpaper's own sound, quiets it under other audio, or mutes it in fullscreen. Volume follows the slider.",
        cards: &[
            Card { key: "audio", title: "Wallpaper audio", desc: "Mutes the wallpaper's own sound, quiets it under other audio, or mutes it in fullscreen. Volume follows the slider." },
        ],
    },
    Page {
        id: "desktop",
        cat: 2,
        icon: '\u{E7F0}',
        name: "Show on desktop",
        blurb: "Overlays drawn on the desktop.",
        cards: &[
            Card { key: "taskbar", title: "Taskbar styling", desc: "The engine's taskbar look over the desktop taskbar." },
            Card { key: "widgets", title: "Desktop widgets", desc: "Clock, weather and stat widgets on the desktop." },
            Card { key: "start-menu", title: "Start Menu styling", desc: "The engine's Start Menu look." },
            Card { key: "hud", title: "Taskbar HUD stats", desc: "Live stats in the taskbar." },
            Card { key: "icons", title: "Desktop icons & files", desc: "Off hides every icon and file on the desktop." },
        ],
    },
    Page {
        id: "sources",
        cat: 2,
        icon: '\u{E8E4}',
        name: "Profiles & sources",
        blurb: "Where wallpapers come from.",
        cards: &[
            Card { key: "we-library", title: "Wallpaper Engine library", desc: "Wallpapers from your installed Wallpaper Engine library and extra folders." },
        ],
    },
    Page {
        id: "hotkeys",
        cat: 3,
        icon: '\u{E76E}',
        name: "Hotkeys",
        blurb: "Keys that control playback from anywhere.",
        cards: &[
            Card { key: "hotkeys", title: "Hotkeys", desc: "Keys that control playback from anywhere." },
        ],
    },
    Page {
        id: "daynight",
        cat: 3,
        icon: '\u{E7E8}',
        name: "Day / night auto-switch",
        blurb: "Swaps the wallpaper at your day and night hours, or follows the Windows theme. Pick a library video for each slot, or leave it on the shared wallpaper.",
        cards: &[
            Card { key: "daynight", title: "Day / night auto-switch", desc: "Swaps the wallpaper at your day and night hours, or follows the Windows theme. Pick a library video for each slot, or leave it on the shared wallpaper." },
        ],
    },
    Page {
        id: "pause",
        cat: 3,
        icon: '\u{E7C4}',
        name: "Pause",
        blurb: "Apps that pause the wallpaper, and when the engine pauses itself.",
        cards: &[
            Card { key: "pause-apps", title: "Pause while running", desc: "Apps that keep the wallpaper paused while they are in front. Type a process name, then press Enter or Add." },
            Card { key: "pause-fullscreen", title: "Pause when a fullscreen app is open", desc: "The wallpaper pauses while a game or video player is fullscreen." },
            Card { key: "pause-covered", title: "Pause when covered by windows", desc: "A window hides the wallpaper anyway, so stop decoding it." },
            Card { key: "pause-focus", title: "Pause when this monitor loses focus", desc: "Pauses the wallpaper on monitors you are not using." },
            Card { key: "power-mode", title: "On battery / power saving", desc: "What the engine does on battery or power saving." },
        ],
    },
    Page {
        id: "startup",
        cat: 4,
        icon: '\u{E895}',
        name: "Startup",
        blurb: "Start the wallpaper with Windows.",
        cards: &[
            Card { key: "startup", title: "Start with Windows", desc: "Start the wallpaper with Windows." },
        ],
    },
    Page {
        id: "updates",
        cat: 4,
        icon: '\u{E8EE}',
        name: "Updates",
        blurb: "Check for a newer release.",
        cards: &[
            Card { key: "updates", title: "Updates", desc: "Check for a newer release." },
        ],
    },
    Page {
        id: "diagnostics",
        cat: 4,
        icon: '\u{E71D}',
        name: "Diagnostics",
        blurb: "Log files, bug report and factory reset.",
        cards: &[
            Card { key: "logs", title: "Log files", desc: "studio.log keeps warnings and errors and rotates at 1 MB, crash.log keeps crashes with a backtrace, and glass.log keeps HyperGlass attach and poll lines. They stay in the RustyWallpaper folder on this PC." },
            Card { key: "report", title: "Report a problem", desc: "Opens the GitHub issue form with your RustyWallpaper version and Windows details filled in. You see and can change every field before posting; log files are not attached for you." },
            Card { key: "reset", title: "Reset defaults", desc: "Every preference back to factory." },
        ],
    },
    Page {
        id: "backup",
        cat: 4,
        icon: '\u{E8FC}',
        name: "Backup",
        blurb: "Save or load a setup file.",
        cards: &[
            Card { key: "setup", title: "Export or import a setup", desc: "Save or load a setup file." },
        ],
    },
    Page {
        id: "links",
        cat: 5,
        icon: '\u{E8F4}',
        name: "Links",
        blurb: "GitHub, Discord and where to get wallpapers.",
        cards: &[
            Card { key: "links", title: "Links", desc: "GitHub, Discord and where to get wallpapers." },
        ],
    },
];

/// The page with this id, by index in `PAGES`.
pub(crate) fn page_index(id: &str) -> Option<usize> {
    PAGES.iter().position(|p| p.id == id)
}

/// A search hit: the page and the card on it, both indices.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Hit {
    pub page: usize,
    pub card: usize,
}

fn words(query: &str) -> Vec<String> {
    query
        .split_whitespace()
        .map(|w| w.to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

/// True when every word of the query appears somewhere in the text.
/// Words rather than the whole phrase, so "mute fullscreen" still finds
/// a card that says "mutes it in fullscreen".
pub(crate) fn text_matches(words: &[String], text: &str) -> bool {
    let lower = text.to_lowercase();
    words.iter().all(|w| lower.contains(w.as_str()))
}

/// Every card whose title, description, page name or category name
/// matches the query. `tr` translates a table string (`crate::i18n::t`);
/// both the English and the translated text are matched, so a Turkish
/// user can type either.
pub(crate) fn search(query: &str, tr: impl Fn(&str) -> String) -> Vec<Hit> {
    let words = words(query);
    if words.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for (pi, page) in PAGES.iter().enumerate() {
        let cat = &CATS[page.cat];
        let mut page_words = vec![
            page.name.to_string(),
            tr(page.name),
            page.blurb.to_string(),
            tr(page.blurb),
            cat.name.to_string(),
            tr(cat.name),
        ];
        page_words.dedup();
        for (ci, card) in page.cards.iter().enumerate() {
            let mut hay: Vec<String> = vec![
                card.title.to_string(),
                tr(card.title),
                card.desc.to_string(),
                tr(card.desc),
            ];
            hay.extend(page_words.iter().cloned());
            if hay.iter().any(|text| text_matches(&words, text)) {
                hits.push(Hit { page: pi, card: ci });
            }
        }
    }
    // Every path to a card reads: page name and card title both matter,
    // so a query that matches a page name lists the whole page once.
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(s: &str) -> String {
        s.to_string()
    }

    #[test]
    fn every_page_is_in_a_listed_category_and_has_cards() {
        for page in PAGES.iter() {
            assert!(page.cat < CATS.len(), "{} has no category", page.id);
            assert!(!page.cards.is_empty(), "{} has no cards", page.id);
            assert!(!page.name.is_empty(), "{} has no name", page.id);
            assert!(!page.blurb.is_empty(), "{} has no blurb", page.id);
        }
    }

    #[test]
    fn page_ids_and_card_keys_are_unique() {
        for (i, page) in PAGES.iter().enumerate() {
            assert!(PAGES[i + 1..].iter().all(|p| p.id != page.id), "duplicate page {}", page.id);
            for (j, card) in page.cards.iter().enumerate() {
                assert!(
                    !page.cards[j + 1..].iter().any(|c| c.key == card.key),
                    "duplicate key {} on {}",
                    card.key,
                    page.id
                );
            }
        }
    }

    #[test]
    fn every_category_has_a_page() {
        for (i, _) in CATS.iter().enumerate() {
            assert!(PAGES.iter().any(|p| p.cat == i), "category {i} has no page");
        }
    }

    #[test]
    fn search_finds_a_card_by_word_and_ignores_case() {
        let hits = search("ACCENT", plain);
        assert!(hits.contains(&Hit { page: 0, card: 0 }), "{hits:?}");
        let hits = search("mute fullscreen", plain);
        assert!(hits.contains(&Hit { page: 4, card: 0 }), "{hits:?}");
    }

    #[test]
    fn search_covers_every_page_name_and_empty_query_finds_nothing() {
        assert!(search("   ", plain).is_empty());
        for (i, page) in PAGES.iter().enumerate() {
            let hits = search(page.name, plain);
            assert!(hits.iter().any(|h| h.page == i), "page name {} not found", page.name);
        }
        assert!(search("no-such-setting-xyz", plain).is_empty());
    }

    #[test]
    fn a_translated_word_finds_the_card_too() {
        // Queries in the user's language match the translated text.
        let hits = search("muter", |s| if s.contains("Mute") { "Muter le son".to_string() } else { s.to_string() });
        assert!(hits.contains(&Hit { page: 4, card: 0 }), "{hits:?}");
    }
}
