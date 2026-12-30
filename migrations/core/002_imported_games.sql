CREATE TABLE imported_games (
    id TEXT PRIMARY KEY NOT NULL,
    source TEXT NOT NULL CHECK (source IN ('steam', 'epic')),
    native_id TEXT NOT NULL CHECK (length(trim(native_id)) > 0),
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    install_path TEXT NOT NULL CHECK (length(trim(install_path)) > 0),
    CHECK (source != 'steam' OR (
        native_id NOT GLOB '*[^0-9]*' AND CAST(native_id AS INTEGER) BETWEEN 1 AND 4294967295
    )),
    UNIQUE (source, native_id, install_path)
) STRICT;

PRAGMA user_version = 2;
