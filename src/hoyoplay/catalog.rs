// Official CN snapshot (launcher_id jGHBHlcOq1), re-checked 2026-12-11:
// getGameConfigs exe_file_name + getGames display.name. abc_cn was reservation-only at that time.
// See docs/hoyoplay-official-sources-research.md. Only nap_cn/hkrpg_cn have local install evidence;
// the others use the same detection rules unverified. Unknown biz falls back to local launcher data.
use super::Region;

pub(super) struct GameConfig {
    pub name: &'static str,
    pub exe: &'static str,
}

pub(super) const GAMES: [(&str, GameConfig); 6] = [
    (
        "hk4e_cn",
        GameConfig {
            name: "原神",
            exe: "YuanShen.exe",
        },
    ),
    (
        "hkrpg_cn",
        GameConfig {
            name: "崩坏：星穹铁道",
            exe: "StarRail.exe",
        },
    ),
    (
        "nap_cn",
        GameConfig {
            name: "绝区零",
            exe: "ZenlessZoneZero.exe",
        },
    ),
    (
        "bh3_cn",
        GameConfig {
            name: "崩坏3",
            exe: "BH3.exe",
        },
    ),
    (
        "hyg_cn",
        GameConfig {
            name: "星布谷地",
            exe: "PetitPlanet.exe",
        },
    ),
    (
        "abc_cn",
        GameConfig {
            name: "崩坏：因缘精灵",
            exe: "NexusAnima.exe",
        },
    ),
];

// Official global snapshot (sg-hyp-api.hoyoverse.com, launcher_id VYTpXlbWo8), 2026-12-11:
// getGameConfigs exe_file_name + getGames(zh-cn) display.name. bh3_global appears five times
// (regional builds, same biz and exe); abc_global was reservation-only. No local evidence yet.
pub(super) const GLOBAL_GAMES: [(&str, GameConfig); 6] = [
    (
        "hk4e_global",
        GameConfig {
            name: "Genshin Impact",
            exe: "GenshinImpact.exe",
        },
    ),
    (
        "hkrpg_global",
        GameConfig {
            name: "崩坏：星穹铁道",
            exe: "StarRail.exe",
        },
    ),
    (
        "nap_global",
        GameConfig {
            name: "绝区零",
            exe: "ZenlessZoneZero.exe",
        },
    ),
    (
        "bh3_global",
        GameConfig {
            name: "Honkai Impact 3rd",
            exe: "BH3.exe",
        },
    ),
    (
        "hyg_global",
        GameConfig {
            name: "星布谷地",
            exe: "PetitPlanet.exe",
        },
    ),
    (
        "abc_global",
        GameConfig {
            name: "崩坏：因缘精灵",
            exe: "NexusAnima.exe",
        },
    ),
];

pub(super) fn games(region: Region) -> &'static [(&'static str, GameConfig)] {
    match region {
        Region::Cn => &GAMES,
        Region::Global => &GLOBAL_GAMES,
    }
}

pub(super) fn find(region: Region, biz: &str) -> Option<&'static GameConfig> {
    games(region)
        .iter()
        .find(|(id, _)| *id == biz)
        .map(|(_, config)| config)
}
