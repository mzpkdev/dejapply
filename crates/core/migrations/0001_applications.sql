-- Resume files, stored once per distinct content under <data dir>/resumes/<stored_name>.
CREATE TABLE resumes (
  id            INTEGER PRIMARY KEY,
  sha256        TEXT    NOT NULL UNIQUE,
  file_name     TEXT    NOT NULL,              -- name of the file that was sent
  original_path TEXT    NOT NULL,              -- where it was when first recorded
  stored_name   TEXT    NOT NULL,              -- <sha256>.<ext> inside resumes/
  label         TEXT,
  size_bytes    INTEGER NOT NULL,
  created_at    TEXT    NOT NULL
) STRICT;

-- One row each time an application is sent.
CREATE TABLE applications (
  id           INTEGER PRIMARY KEY,
  company      TEXT,                           -- the employer; NULL when an agency hides it
  company_key  TEXT,                           -- normalized company, for duplicate checks
  agency       TEXT,                           -- recruitment agency, if any
  agency_key   TEXT,
  title        TEXT    NOT NULL,
  title_key    TEXT    NOT NULL,
  posting_url  TEXT,
  url_key      TEXT,                           -- normalized URL, for duplicate checks
  source       TEXT,                           -- job board or site, e.g. LinkedIn
  external_id  TEXT,                           -- the job board's own posting id
  location     TEXT,
  work_mode    TEXT    CHECK (work_mode IN ('remote', 'hybrid', 'onsite')),
  salaries     TEXT    NOT NULL DEFAULT '[]' CHECK (json_valid(salaries)),  -- JSON: SalaryRange[]
  description  TEXT    NOT NULL DEFAULT '',    -- the posting, as markdown, when applied
  cover_letter TEXT,
  answers      TEXT    NOT NULL DEFAULT '[]' CHECK (json_valid(answers)),   -- JSON: Answer[]
  resume_id    INTEGER REFERENCES resumes (id),
  applied_on   TEXT    NOT NULL,               -- YYYY-MM-DD
  status       TEXT    NOT NULL,               -- latest status in the timeline
  status_since TEXT    NOT NULL,               -- YYYY-MM-DD of that status
  created_at   TEXT    NOT NULL,
  CHECK (company IS NOT NULL OR agency IS NOT NULL)
) STRICT;

CREATE INDEX applications_company_key ON applications (company_key);
CREATE INDEX applications_agency_key ON applications (agency_key);
CREATE INDEX applications_url_key ON applications (url_key);
CREATE INDEX applications_status ON applications (status);
CREATE INDEX applications_applied_on ON applications (applied_on);

-- What happened after applying: status changes and notes.
CREATE TABLE timeline_events (
  id             INTEGER PRIMARY KEY,
  application_id INTEGER NOT NULL REFERENCES applications (id) ON DELETE CASCADE,
  occurred_on    TEXT    NOT NULL,             -- YYYY-MM-DD
  status         TEXT,                         -- set when the event changes the status
  note           TEXT,
  origin         TEXT    NOT NULL CHECK (origin IN ('mcp', 'ui')),
  created_at     TEXT    NOT NULL,
  CHECK (status IS NOT NULL OR note IS NOT NULL)
) STRICT;

CREATE INDEX timeline_events_application ON timeline_events (application_id, occurred_on);

-- Full-text search over applications, kept in sync by triggers.
CREATE VIRTUAL TABLE applications_fts USING fts5 (
  company, agency, title, location, description,
  content = 'applications', content_rowid = 'id',
  tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TRIGGER applications_fts_insert AFTER INSERT ON applications BEGIN
  INSERT INTO applications_fts (rowid, company, agency, title, location, description)
  VALUES (new.id, new.company, new.agency, new.title, new.location, new.description);
END;

CREATE TRIGGER applications_fts_delete AFTER DELETE ON applications BEGIN
  INSERT INTO applications_fts (applications_fts, rowid, company, agency, title, location, description)
  VALUES ('delete', old.id, old.company, old.agency, old.title, old.location, old.description);
END;

CREATE TRIGGER applications_fts_update AFTER UPDATE ON applications BEGIN
  INSERT INTO applications_fts (applications_fts, rowid, company, agency, title, location, description)
  VALUES ('delete', old.id, old.company, old.agency, old.title, old.location, old.description);
  INSERT INTO applications_fts (rowid, company, agency, title, location, description)
  VALUES (new.id, new.company, new.agency, new.title, new.location, new.description);
END;
