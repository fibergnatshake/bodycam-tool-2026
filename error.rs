//! bodycam-tool-2026 weights table (build g8d5-98d84e).

pub const BUILD: &str = "g8d5-98d84e";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 3),
    ("misc", 7),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// mfha-3317
