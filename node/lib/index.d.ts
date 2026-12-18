export declare interface Game {
    _type: string;
    id: string;
    match_identity?: MatchIdentity;
    name: string;
    path: string | undefined;
    commands: GameCommands;
    state: GameState;
}

export declare interface MatchIdentity {
    kind: "epic";
    catalog_namespace: string;
    catalog_item_id: string;
}

export declare interface GameCommands {
    install: Array<string> | undefined;
    launch: Array<string> | undefined;
    uninstall: Array<string> | undefined;
}

export declare interface GameState {
    installed: boolean;
    needs_update: boolean;
    downloading: boolean;
    total_bytes: number | undefined;
    received_bytes: number | undefined;
}


export declare const manager: {
    install_game(game: Game): void;

    launch_game(game: Game): void;

    get_processes(game: Game): Array<number> | undefined;

    close_game(game: Game): void;
}

export declare const amazon: {
    executable(): string | undefined;

    find(id: string): Game | undefined;

    games(): Array<Game>;
}

export declare const blizzard: {
    executable(): string | undefined;

    find(id: string): Game | undefined;

    games(): Array<Game>;
}

export declare const epicgames: {
    executable(): string | undefined;

    find(id: string): Game | undefined;

    games(): Array<Game>;
}

export declare const gog: {
    executable(): string | undefined;

    find(id: string): Game | undefined;

    games(): Array<Game>;
}

export declare const origin: {
    executable(): string | undefined;

    find(id: string): Game | undefined;

    games(): Array<Game>;
}

export declare const riotgames: {
    executable(): string | undefined;

    find(id: string): Game | undefined;

    games(): Array<Game>;
}

export declare const steam: {
    executable(): string | undefined;

    find(id: string): Game | undefined;

    games(): Array<Game>;
}

export declare const ubisoft: {
    executable(): string | undefined;

    find(id: string): Game | undefined;

    games(): Array<Game>;
}

/** Windows registered Rail games; backend errors throw. */
export declare const wegame: {
    executable(): string;
    find(id: string): Game;
    games(): Array<Game>;
};

/** Windows CN registered installations/downloads (nap_cn/hkrpg_cn); backend errors throw. */
export declare const hoyoplay: {
    executable(): string;
    find(id: string): Game;
    games(): Array<Game>;
};

/** Windows installed games of registered KuroGames launchers; id is the catalog gameId (e.g. G152); backend errors throw. */
export declare const kurogames: {
    executable(): string;
    find(id: string): Game;
    games(): Array<Game>;
};

/** Windows installed games under a registered Hypergryph launcher's games directory; id is the game appcode; backend errors throw. */
export declare const hypergryph: {
    executable(): string;
    find(id: string): Game;
    games(): Array<Game>;
};

/** Windows standalone single-game launchers (e.g. perfectworld.1289, netease.h72); executable() always throws; backend errors throw. */
export declare const standalone: {
    executable(): string;
    find(id: string): Game;
    games(): Array<Game>;
};
