-- A checkpoint is not an application. Only a confirmed send enters the journal.
CREATE TABLE submission_attempts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    staged_at TEXT NOT NULL,
    resume_file_id INTEGER NOT NULL REFERENCES resume_files(id),
    prior_application_id INTEGER NOT NULL,
    draft TEXT CHECK (draft IS NULL OR json_valid(draft)),
    aliases TEXT NOT NULL CHECK (json_valid(aliases)),
    state TEXT NOT NULL CHECK (state IN ('pending', 'sent', 'unsent')),
    application_id INTEGER UNIQUE REFERENCES applications(id),
    CHECK ((state = 'pending') = (draft IS NOT NULL)),
    CHECK ((state = 'sent') = (application_id IS NOT NULL))
) STRICT;
CREATE INDEX pending_submissions ON submission_attempts(state, id);
