PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
BEGIN IMMEDIATE;
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY,
    role TEXT NOT NULL CHECK(role IN ('owner','moderator','builder','visitor'))
) STRICT;
CREATE TABLE IF NOT EXISTS devices (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id),
    label TEXT NOT NULL,
    digest BLOB NOT NULL UNIQUE,
    expires INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS invitations (
    digest BLOB PRIMARY KEY,
    role TEXT NOT NULL,
    user_id INTEGER REFERENCES users(id),
    issued_by INTEGER REFERENCES devices(id) ON DELETE CASCADE,
    expires INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS versions (
    world TEXT NOT NULL,
    revision INTEGER NOT NULL CHECK(revision > 0),
    author INTEGER NOT NULL REFERENCES users(id),
    data BLOB NOT NULL,
    forked_from TEXT,
    base_revision INTEGER NOT NULL,
    PRIMARY KEY (world,revision)
) STRICT;
CREATE TABLE IF NOT EXISTS scores (
    user_id INTEGER NOT NULL REFERENCES users(id),
    challenge TEXT NOT NULL,
    ticks INTEGER NOT NULL CHECK(ticks > 0),
    PRIMARY KEY(user_id,challenge)
) STRICT;
CREATE TABLE IF NOT EXISTS edits (
    world TEXT NOT NULL, revision INTEGER NOT NULL,
    x INTEGER NOT NULL, y INTEGER NOT NULL, z INTEGER NOT NULL,
    before_id INTEGER NOT NULL, after_id INTEGER NOT NULL,
    PRIMARY KEY(world, revision),
    FOREIGN KEY(world,revision) REFERENCES versions(world,revision)
) STRICT;
PRAGMA user_version = 1;
COMMIT;
