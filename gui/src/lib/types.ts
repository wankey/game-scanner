// Mirrors `game_scanner::prelude::GameType` and `Op` enum exactly.
// `Op` is renamed to snake_case on the Rust side via #[serde(rename_all = "snake_case")].

export type GameType =
  | "amazongames"
  | "blizzard"
  | "epicgames"
  | "gog"
  | "origin"
  | "riotgames"
  | "steam"
  | "ubisoft"
  | "xbox"
  | "wegame"
  | "hoyoplay"
  | "kurogames"
  | "hypergryph"
  | "standalone";

export const ALL_GAME_TYPES: GameType[] = [
  "amazongames",
  "blizzard",
  "epicgames",
  "gog",
  "origin",
  "riotgames",
  "steam",
  "ubisoft",
  "xbox",
  "wegame",
  "hoyoplay",
  "kurogames",
  "hypergryph",
  "standalone",
];

export const LAUNCHER_LABELS: Record<GameType, string> = {
  amazongames: "Amazon Games",
  blizzard: "Blizzard",
  epicgames: "Epic Games",
  gog: "GOG",
  origin: "Origin",
  riotgames: "Riot Games",
  steam: "Steam",
  ubisoft: "Ubisoft",
  xbox: "Xbox / Microsoft Store",
  wegame: "WeGame",
  hoyoplay: "米哈游启动器 / HoYoPlay",
  kurogames: "库洛游戏 / KuroGames",
  hypergryph: "鹰角启动器 / Hypergryph",
  standalone: "独立启动器 / Standalone",
};

export type Op =
  | "list"
  | "find"
  | "executable"
  | "install"
  | "launch"
  | "uninstall"
  | "processes"
  | "close";

export const OP_LABELS: Record<Op, string> = {
  list: "List",
  find: "Find",
  executable: "Executable",
  install: "Install",
  launch: "Launch",
  uninstall: "Uninstall",
  processes: "Get Processes",
  close: "Close",
};

export type MatchIdentity = {
  kind: "epic";
  catalog_namespace: string;
  catalog_item_id: string;
};

export interface Game {
  _type: string;
  id: string;
  match_identity: MatchIdentity | null;
  name: string;
  path: string | null;
  commands: {
    install: string[] | null;
    launch: string[] | null;
    uninstall: string[] | null;
  };
  state: {
    installed: boolean;
    needs_update: boolean;
    downloading: boolean;
    total_bytes: number | null;
    received_bytes: number | null;
  };
}

export type Capabilities = Record<GameType, Op[]>;
