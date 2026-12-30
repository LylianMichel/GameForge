CREATE TABLE catalog_identity_links (
    identity_key TEXT PRIMARY KEY NOT NULL,
    group_id TEXT NOT NULL
) STRICT;

CREATE INDEX catalog_identity_links_group_id ON catalog_identity_links (group_id);

CREATE INDEX imported_games_steam_identity_path
ON imported_games (CAST(native_id AS INTEGER), install_path) WHERE source = 'steam';

CREATE VIEW catalog_entries AS
SELECT g.id, g.title, i.executable_path, g.steam_app_id, NULL AS install_path,
       'manual' AS source, NULL AS native_id,
       CASE WHEN g.steam_app_id IS NULL THEN 'manual:' || g.id
            ELSE 'steam:' || g.steam_app_id END AS identity_key
FROM games g JOIN installations i ON i.game_id = g.id
UNION ALL
SELECT id, title, NULL, CASE WHEN source = 'steam' THEN CAST(native_id AS INTEGER) END,
       install_path, source, native_id,
       CASE WHEN source = 'steam' THEN 'steam:' || CAST(native_id AS INTEGER)
            ELSE 'epic:' || native_id END
FROM imported_games;

PRAGMA user_version = 3;
