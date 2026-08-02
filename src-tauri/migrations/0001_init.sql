CREATE TABLE hiring_rounds (
  id                    INTEGER PRIMARY KEY AUTOINCREMENT,
  title                 TEXT NOT NULL,
  criteria_text         TEXT NOT NULL,
  required_skills       TEXT NOT NULL DEFAULT '[]',
  min_years_experience  REAL,
  created_at            TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE candidates (
  id                 INTEGER PRIMARY KEY AUTOINCREMENT,
  hiring_round_id    INTEGER NOT NULL REFERENCES hiring_rounds(id) ON DELETE CASCADE,
  name               TEXT,
  source_filename    TEXT NOT NULL,
  file_path          TEXT NOT NULL,
  status             TEXT NOT NULL CHECK (status IN ('qualified', 'rejected', 'error')),
  matched_skills     TEXT NOT NULL DEFAULT '[]',
  missing_skills     TEXT NOT NULL DEFAULT '[]',
  years_experience   REAL,
  ai_rationale       TEXT,
  scanned_at         TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_candidates_hiring_round ON candidates(hiring_round_id);

CREATE TABLE settings (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
