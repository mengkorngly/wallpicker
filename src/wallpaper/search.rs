use crate::wallpaper::model::Wallpaper;
use nucleo_matcher::{
    Config, Matcher, Utf32Str,
    pattern::{CaseMatching, Normalization, Pattern},
};
use std::cmp::Reverse;

/// Index of the wallpaper whose `<folder>/<filename>` best fuzzy-matches the `query`.
/// Ties go to the first
pub fn best_match(wallpapers: &[Wallpaper], query: &str) -> Option<usize> {
    if query.trim().is_empty() {
        return None;
    }

    let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
    let mut matcher = Matcher::new(Config::DEFAULT.match_paths());
    let mut buf = Vec::new();

    wallpapers
        .iter()
        .enumerate()
        .filter_map(|(i, wp)| {
            let hs = haystack(wp);

            pattern
                .score(Utf32Str::new(&hs, &mut buf), &mut matcher)
                .map(|score| (i, score))
        })
        .max_by_key(|&(i, score)| (score, Reverse(i)))
        .map(|(i, _)| i)
}

/// Parent folder's name then file name
fn haystack(wp: &Wallpaper) -> String {
    let folder = wp
        .path
        .parent()
        .and_then(|p| p.file_name())
        .unwrap_or_default();

    format!("{}/{}", folder.to_string_lossy(), wp.name)
}
