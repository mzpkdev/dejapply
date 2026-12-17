-- Journal entries stay independent from imported jobs. One position can have
-- several source listings. Dismissing it hides the whole group.
CREATE TABLE positions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  dismissed INTEGER NOT NULL DEFAULT 0 CHECK (dismissed IN (0, 1))
) STRICT;

CREATE TABLE position_listings (
  id INTEGER PRIMARY KEY,
  position_id INTEGER NOT NULL REFERENCES positions(id),
  board TEXT NOT NULL,
  external_id TEXT NOT NULL,
  slug TEXT NOT NULL,
  match_key TEXT,
  company_key TEXT NOT NULL,
  title_key TEXT NOT NULL,
  search_text TEXT NOT NULL,
  remote INTEGER NOT NULL,
  payload TEXT NOT NULL CHECK (json_valid(payload)),
  first_seen TEXT NOT NULL,
  last_seen TEXT NOT NULL,
  salary_changed_at TEXT,
  expires_at TEXT,
  UNIQUE (board, external_id),
  UNIQUE (board, slug)
) STRICT;
CREATE INDEX listings_position ON position_listings(position_id);
CREATE INDEX listings_match ON position_listings(match_key);

-- Board keyword searches can match description text absent from the summary.
CREATE TABLE listing_keywords (
  keyword TEXT NOT NULL,
  listing_id INTEGER NOT NULL REFERENCES position_listings(id) ON DELETE CASCADE,
  PRIMARY KEY (keyword, listing_id)
) STRICT;

CREATE TABLE position_syncs (
  board TEXT NOT NULL,
  keyword TEXT NOT NULL,
  remote INTEGER NOT NULL,
  last_success TEXT NOT NULL,
  page INTEGER NOT NULL,
  has_more INTEGER NOT NULL,
  PRIMARY KEY (board, keyword, remote)
) STRICT;
