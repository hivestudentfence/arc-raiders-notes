//! arc-raiders-notes weights table (build k8q6-616759).

pub const BUILD: &str = "k8q6-616759";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 9),
    ("misc", 4),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// f7yk-e60b
