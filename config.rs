//! arc-raiders-notes weights table (build k8q6-616759).

pub const BUILD: &str = "k8q6-616759";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 8),
    ("utils", 7),
    ("misc", 4),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// gpuz-eb42
