-- One table for everything that syncs. `seq` grows with every accepted write,
-- so a client asks for "seq > my cursor".
CREATE TABLE IF NOT EXISTS items (
  kind       TEXT    NOT NULL,
  key        TEXT    NOT NULL,
  updated_at TEXT    NOT NULL,
  data       TEXT    NOT NULL,
  device     TEXT    NOT NULL,
  seq        INTEGER NOT NULL,
  PRIMARY KEY (kind, key)
);
CREATE UNIQUE INDEX IF NOT EXISTS items_seq ON items (seq);
