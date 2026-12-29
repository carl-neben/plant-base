CREATE TABLE plants_new (
  id    INTEGER PRIMARY KEY AUTOINCREMENT,
  name  TEXT NOT NULL
) STRICT;

INSERT INTO plants_new (id, name) SELECT id, name FROM plants;
DROP TABLE plants;
ALTER TABLE plants_new RENAME TO plants;
