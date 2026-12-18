//! Games recognised under a Hypergryph launcher's `games` directory.
//!
//! The launcher keeps its game list in encrypted files, so the catalog is
//! built in. Only games with real-machine install evidence are enabled; see
//! `docs/field-research/2026-12-18-hypergryph-kuro/`.

pub(super) struct CatalogGame {
    /// Launcher appcode; becomes `Game.id` and must match GM `platformGameId`.
    pub id: &'static str,
    pub name: &'static str,
    /// Launch file at the game root.
    pub exe: &'static str,
    /// Unity data directory holding `app.info` and `globalgamemanagers`.
    pub data_dir: &'static str,
    /// Second line of `app.info` (Unity product name).
    pub product: &'static str,
}

/// `app.info` first line (Unity company name) for every catalog game.
pub(super) const COMPANY: &str = "Hypergryph";

pub(super) const GAMES: &[CatalogGame] = &[
    // CN, launcher 1.6.0, game 1.7.2 (installed on a real machine).
    CatalogGame {
        id: "6LL0KJuqHBVz33WK",
        name: "明日方舟：终末地",
        exe: "Endfield.exe",
        data_dir: "Endfield_Data",
        product: "Endfield",
    },
    // Known only from launcher logs, no install layout evidence yet:
    // arknights `GzD1CpaWgmSq1wew`, popucom `Vp2jukCCSUGztqli`.
];
