CREATE TABLE games (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    steam_app_id INTEGER CHECK (steam_app_id BETWEEN 1 AND 4294967295)
) STRICT;

CREATE TABLE installations (
    id TEXT PRIMARY KEY NOT NULL,
    game_id TEXT NOT NULL UNIQUE REFERENCES games(id) ON DELETE CASCADE,
    executable_path TEXT NOT NULL,
    path_key TEXT NOT NULL UNIQUE
) STRICT;

PRAGMA user_version = 1;
