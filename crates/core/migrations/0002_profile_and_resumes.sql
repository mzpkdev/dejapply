-- Files that were sent are now "resume files"; "resumes" are documents built from the profile.
ALTER TABLE resumes RENAME TO resume_files;
ALTER TABLE applications RENAME COLUMN resume_id TO resume_file_id;

-- Your details, skills and experience: one JSON document (see Profile in model).
CREATE TABLE profile (
  id         INTEGER PRIMARY KEY CHECK (id = 1),
  data       TEXT    NOT NULL CHECK (json_valid(data)),
  updated_at TEXT    NOT NULL
) STRICT;

-- Resumes tailored from the profile: their own copy of the content, rendered with a template.
CREATE TABLE resumes (
  id         INTEGER PRIMARY KEY,
  name       TEXT    NOT NULL,
  template   TEXT    NOT NULL,
  content    TEXT    NOT NULL CHECK (json_valid(content)),  -- JSON: ResumeContent
  created_at TEXT    NOT NULL,
  updated_at TEXT    NOT NULL
) STRICT;

-- PDFs exported from a resume remember which one they came from.
ALTER TABLE resume_files ADD COLUMN resume_id INTEGER REFERENCES resumes (id) ON DELETE SET NULL;

-- For PDFs exported from a resume: sha256 of the HTML they were printed from, so an export
-- of unchanged HTML reuses the earlier PDF (browsers stamp each PDF with its creation time).
ALTER TABLE resume_files ADD COLUMN html_sha256 TEXT;
