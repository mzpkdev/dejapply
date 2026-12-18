# Déjà Apply

Déjà Apply keeps a local record of your job applications. Check whether you've applied somewhere
before, review the original posting and résumé, and see what happened next.

New applications come in only through the MCP server, usually from an AI assistant. The desktop
app is for browsing them; the only thing you can edit there is an application's timeline.

It also keeps your **profile**, the detailed source of truth about you: contact details, every
job with its achievements, projects, skills, education, certifications and languages. Each
entry can carry private details and notes that are never printed; they give an assistant the
context to tailor well. **Resumes** are tailored copies of the profile, edited per job in the
app or over MCP and exported to PDF with an HTML + CSS template.

## Available positions

Open **Positions** to browse the jobs saved in SQLite, newest discoveries first.
Use **Add position** to save a job from any site. Paste the posting URL and enter
the job title and company. Cities, work mode, seniority and skills are optional.
The form saves locally without fetching the link or recording an application.
Choose **Manual** to find these jobs again. Click the title to open the original link.
Board refreshes don’t update manual entries. Dismiss them when they close.

Typing, choosing a source, and switching filters search your local collection. **Search
boards** sends the keyword and remote preference to the selected sources. Both manual
searches and **Refresh** fetch up to three pages per board starting at page one.
**Load more from boards** continues from each board’s saved page in batches of
up to three, even after restarting the app. Each page is saved as it arrives.

Open **Filters** to narrow saved results by city, company, exact skill, seniority,
work mode, contract or disclosed salary. City and company accept partial names
and ignore Polish accents. **Reaches (PLN)** matches a salary range whose upper
bound reaches the amount for the chosen pay period. For open-ended offers it uses
the advertised starting amount. Contract and pay filters rely on the salary data
the board provides. A single listing must match all filters, even when several
sources share a row. **Clear filters** keeps the keyword, source and view.

Choose **All sources** to search the eight boards concurrently, or select a board to
search it alone. Expand the source count to see the last update and page for each board.
Each source stops independently when it runs out of pages or repeats a page.

| Board                                       | MCP `board`     | Search coverage                                                                                                                                  |
| ------------------------------------------- | --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| No Fluff Jobs                               | `no_fluff_jobs` | Reads new results from **Load more** up to five pages of exact matches.                                                                          |
| Just Join IT                                | `just_join_it`  | Follows **Next** and numbered links.                                                                                                             |
| theprotocol.it                              | `the_protocol`  | IT jobs by keyword, with remote filters and numbered pages.                                                                                      |
| Solid.jobs                                  | `solid_jobs`    | One public page of up to 30 offers. Common technologies have their own pages. Other terms filter the available IT or remote IT listings locally. |
| Bulldogjob                                  | `bulldogjob`    | Treats the keyword as a technology tag. Salary summaries lack a pay period, so check the posting for pay.                                        |
| Pracuj.pl                                   | `pracuj`        | IT development and administration categories. A posting advertised in multiple cities appears once with a representative link.                   |
| [Civil service](https://rekrutacje.gov.pl/) | `civil_service` | Open Polish government vacancies, 20 per page. Deadlines include the final day in Poland. Remote means remote work is possible.                  |
| [COI](https://www.coi.gov.pl/oferty-pracy)  | `coi`           | Centralny Ośrodek Informatyki. Includes the offers behind **Więcej ofert** in one request. Filters the title, category and location locally.     |

COI pay ranges without a period appear as published in `salaryText`. They qualify
for the salary-only filter and stay out of minimum hourly or monthly comparisons.

While Positions is open, all boards check their unfiltered first page in the
background every three minutes. A failed request leaves
saved jobs intact. This is a growing collection of pages you have fetched. A listing
missing from a later page may still be open. Only a source-provided expiry date moves
a job to **Expired**, and only once all its listings have expired. Check **Last seen**
and open the original posting to verify availability.

A repeated board ID or posting link updates a listing in place. **New in 24 hours**
uses the first time the app saw a position. **Salary changed** includes listings whose
advertised pay changed after import. **Dismiss** hides a position across refreshes and
restarts. Use **Dismissed** to restore it.

One listing from each board can share a row when the employer, title, seniority, work
mode and cities match (cities are ignored for remote work). All source links remain available.
For less certain matches at the same employer, the newer row shows **Possible duplicate**
with a link to the earlier posting. Matching considers title, seniority, work mode, skills
and comparable salary ranges. **Remove** hides only the flagged row across scrapes.
Restore it under **Dismissed**.

**Already applied** means a posting URL or board ID matched your
journal. **Similar application** is a weaker employer or agency and title match, so it
still appears under **Not applied**. Browsing and importing jobs never record applications.

The scrapers read embedded data from public search pages. If one site changes its
markup or declines a request, other boards can still show results. To check all eight live, run
`cargo test -p dejapply-scraping live_positions -- --ignored`.

## Architecture

```
crates/core/     Rust: SQLite storage, migrations, domain logic. Shared by both binaries.
crates/scraping/ Rust: public job board scrapers shared by the desktop and MCP server.
crates/mcp/      Rust: MCP server over stdio (`dejapply-mcp`), started by the MCP client.
src-tauri/       Rust: Tauri 2 desktop app, exposes commands to the UI.
src/             React UI: TanStack Router (file-based, src/routes) + TanStack Query, Tailwind.
src/bindings/    TypeScript types generated from Rust structs by ts-rs (`pnpm bindings`).
```

Both binaries open the same database in WAL mode, so the app can stay open while the MCP server
writes. Data lives in `~/.local/share/dejapply/`: `tracker.db`, `resumes/` (every resume file
sent or exported, stored once per content) and `templates/` (your own resume templates). Set
`DEJAPPLY_DATA_DIR` to use another folder, for example a scratch one while developing.

### Upgrading from hopesndreams

Close the old app and any running MCP servers before upgrading. Run `pnpm app:install`,
then remove the old Claude Code registration with `claude mcp remove --scope user hopesndreams`
and add the new one as shown under [Installing](#installing).

On first launch, the app or MCP server moves `~/.local/share/hopesndreams/` to
`~/.local/share/dejapply/` only if the new folder doesn't exist. If both folders exist,
it uses the new one and leaves the old one alone. Setting `DEJAPPLY_DATA_DIR` to a custom
path skips the move.

## Resumes and PDF export

In the app, **Create from profile** opens a draft with everything printable in the profile.
Trim, reorder and reword it for the job. The CV joins your library when you first click **Save**.
Use custom sections for courses, talks or other entries. Their titles, subtitles, dates and URLs
print on the CV. Private entry details stay in the profile.
The optional footer note in Basics prints at the end of Classic. Timeline PDFs repeat
short notes and page numbers in the bottom margin. Longer notes print once at the end.
Timeline places custom sections named “Specializations” before skill groups and
“Open Source” after languages. Projects follow in the sidebar, before education and
certifications. Other custom sections come last.

Choose `classic` for a simple layout or `timeline` for a work history with a compact sidebar.
Both templates omit a repeated issuer when a certificate title starts with the complete issuer
name, as in “GitHub Advanced Security”. The saved issuer stays intact.
Timeline embeds [Quicksand](https://github.com/google/fonts/tree/main/ofl/quicksand)
for headings and body text so Polish characters and curly quotes use the same font as the surrounding text.
The template helpers `{{ quicksand() }}` and `{{ tenali() }}` work offline and include the
[Quicksand](crates/core/templates/timeline/OFL.txt) and
[Tenali](crates/core/templates/timeline/Tenali-OFL.txt) licenses.

Open **ATS view** in the builder to see text extracted from the saved CV’s PDF. This
creates an export if needed. The parser reads PDF content in stream order. Other
parsers can interleave columns or place contact details differently.

For Timeline CVs with work experience, ATS view also checks the same PDF with Poppler’s
`pdftotext` in its default reading order. It flags pages where unique employer names,
summaries or bullets change order, or where custom sidebar entries interrupt a job.
The optional `readingOrderWarning` field in `resume_ats_text` carries the same advice.
If `pdftotext` is unavailable, you still get the built-in extraction and a notice.
This check skips missing or repeated phrases and cannot predict every parser.
Use Classic for a single-column work history when uploading to a recruitment system.

Templates use [minijinja](https://docs.rs/minijinja) HTML and a stylesheet. Your own go in
`templates/<name>/template.html` and `style.css` under the data folder, or are saved with the
`save_template` MCP tool. A template gets the content as `resume` (see
`src/bindings/ResumeContent.ts`), the stylesheet as `css`, and the filters `month`
(`"2024-03"` → `Mar 2024`) and `daterange(end)` (`Mar 2021 – Present`).

PDFs are printed by a headless Chromium-based browser over the DevTools protocol: Chromium,
Chrome, Brave or Edge, whichever is found first on `PATH` (set `DEJAPPLY_BROWSER` to pick
one). The HTML and PDF travel over a local websocket, so sandboxed browsers such as Flatpak
Chrome work too. Exporting unchanged content again reuses the earlier PDF.

## Setup

Tauri on Linux needs the WebKitGTK development packages:

```sh
sudo apt install libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
pnpm install
```

## Scripts

```sh
pnpm dev            # desktop app with hot reload (Vite + Tauri), nothing installed
pnpm app:install    # build and install the app and MCP server for your user (no sudo)
pnpm build          # bundle the desktop app as a .deb under target/release/bundle/deb
pnpm mcp:build      # build the MCP server into target/release/dejapply-mcp
pnpm mcp:install    # install it to ~/.cargo/bin (rerun after changing the server)
pnpm bindings       # regenerate src/bindings after changing a Rust type that derives TS
pnpm check          # typecheck, lint (oxlint + clippy), format check, tests (Vitest + cargo)
cargo test -p dejapply-core -- --ignored pdf   # print both templates with a real browser
pnpm format         # oxfmt + cargo fmt
```

## Installing

```sh
pnpm app:install
codex mcp add dejapply -- "$HOME/.cargo/bin/dejapply-mcp"               # once for Codex
claude mcp add --scope user dejapply -- "$HOME/.cargo/bin/dejapply-mcp"   # once
```

`app:install` puts the app in `~/.local/bin` with an app menu entry and the MCP server in
`~/.cargo/bin`. Rerun it after changes: it updates both together, so they always agree on the
database schema, and it never touches your data. Close and reopen the app to get the new
version. Restart existing Codex or Claude sessions to pick up the new MCP server.
Each client starts its own server. The desktop app can stay closed.

## MCP tools

| Tool                                                                                                    | What it does                                                                                                                                     |
| ------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `add_position`                                                                                          | Saves a job from any site using `url`, `title` and `company`. Optional fields are `cities`, `workMode`, `seniority` and `skills`.                |
| `search_positions`                                                                                      | Reads saved positions with filters and cursor pagination, including posting links, salaries and application matches.                             |
| `refresh_positions`                                                                                     | Follows search results on one or all boards and saves the listings to Positions.                                                                 |
| `check_applied`                                                                                         | Finds earlier applications by posting URL, job board id, company (legal forms like "sp. z o.o." ignored) and similar titles.                     |
| `stage_application`                                                                                     | Saves a pending submission with its listing aliases and the exact PDF.                                                                           |
| `list_pending_applications`                                                                             | Lists unresolved attempts with their upload paths and SHA-256 hashes.                                                                            |
| `resolve_application`                                                                                   | Records a verified send once or releases a verified unsent attempt.                                                                              |
| `record_application`                                                                                    | Saves the posting, salary ranges, cover letter, form answers and a copy of the resume. Refuses likely duplicates unless `allowDuplicate` is set. |
| `add_timeline_event`                                                                                    | Adds a status change and/or note.                                                                                                                |
| `search_applications`                                                                                   | Full-text search over company, agency, title, location and posting text, with a status filter.                                                   |
| `get_application`                                                                                       | Everything recorded about one application.                                                                                                       |
| `get_profile`, `update_profile_basics`, `save_profile_item`, `delete_profile_item`, `move_profile_item` | Read and edit the profile. Basics take partial updates; items are added with id 0 and replaced whole.                                            |
| `save_profile_items`                                                                                    | Saves a batch in order and returns the section and ID for each item.                                                                             |
| `list_resumes`, `get_resume`, `create_resume`, `update_resume`, `delete_resume`                         | Tailored resumes. `create_resume` without content copies the profile.                                                                            |
| `export_resume_pdf`                                                                                     | Prints a resume to PDF, stores it, and optionally copies it to `copyTo`. `record_application` takes `resumeId` to export and record in one step. |
| `resume_ats_text`                                                                                       | Returns the saved PDF’s `text` and an optional `readingOrderWarning` for Timeline.                                                               |
| `list_templates`, `get_template`, `save_template`                                                       | Resume templates; your own are checked by rendering sample content before saving.                                                                |

### Import profile entries in order

Call `save_profile_items` with a nonempty array of entries using the same fields as
`save_profile_item`. For example, to import skills in the order they should appear on a new CV, send

```json
{
  "items": [
    { "section": "skill", "name": "Rust", "category": "Languages" },
    { "section": "skill", "name": "Go", "category": "Languages" }
  ]
}
```

The response lists `{section, id}` pairs under `items` in request order. Existing IDs replace
whole entries in place first. With an omitted or zero ID, the tool reuses an exact match
after cleanup, including private fields, or appends the entry in order within its section.
An unchanged retry keeps the same IDs. Use those IDs for edits. Invalid entries or repeated
targets roll back the whole batch. Saved CVs stay unchanged.

### Search saved positions

`search_positions` reads the same local collection as the desktop app. An empty
request returns the 10 most recently discovered available positions. For example,
to find remote senior React jobs that reach 18,000 PLN per month, send

```json
{
  "workMode": "remote",
  "skill": "React",
  "seniority": "senior",
  "minimumPln": 18000,
  "payPeriod": "month",
  "limit": 5
}
```

Combine these with `keyword`, `board`, `city`, `company`, `contract`, `salaryOnly` and
`view` (`available`, `new`, `not_applied`, `salary_changed`, `dismissed` or `expired`).
The [desktop filters](#available-positions) apply to the same listing. Each position
appears once, with its matching source first in `sources`. Check `appliedId` for a
confirmed application, `similarId` for a possible one and `possibleDuplicateUrl`
for an earlier posting.

Set `limit` from 1 to 50. The result includes `positions`, the current matching
`total` across all pages and `nextCursor`. For the next page, repeat the filters
and pass the returned object as `cursor`. Stop when `nextCursor` is null. Start
over without a cursor when changing filters or checking for newer jobs.

### Refresh job boards

Call `refresh_positions` with `{"keyword":"React","remote":true,"maxPages":5}` to search
all eight boards concurrently, even while the app is closed. The default is three pages per
board. Set `maxPages` from 1 to 10, including the starting `page` (default 1). Use
the `board` values in [Available positions](#available-positions) for a single source,
for example `{"board":"pracuj","keyword":"Java","page":2}`. An all-board request skips
sources beyond their page limit. Paginated sources are capped at 200 pages, or five
for No Fluff Jobs.

Each source reports `pagesScraped`, `nextPage`, counts, any error and up to 20 summaries.
Pass its `nextPage` as `page` with the same board and search filters to continue or retry
a failed page. A null value means the end of the accessible results. The imported count
includes updates to saved listings and counts each listing once per board per call.

For COI, call `refresh_positions` with `{"board":"coi"}`, then `search_positions`
with `{"board":"coi","limit":50}`. A refresh previews up to 20 listings even when it
imports more. Use `civil_service` in the same calls for government vacancies.

### Recover an interrupted submission

These MCP tools only update the local tracker. They never submit a form.

1. Call `check_applied` before applying. Inspect both `matches` and `pending`. If an
   attempt is pending, verify its outcome with the portal before doing anything else.
2. Immediately before an authorized submission, call `stage_application` with the
   usual application details, a listing identifier and exactly one of `resumeFileId`
   (the exported PDF's file ID), `resumePath` (absolute PDF path) or `resumeId`
   (export now). Include `positionId` to capture a saved group's links and IDs.
   Add other known links or source IDs in `aliases`.

   ```json
   {
     "company": "Example",
     "title": "Developer",
     "postingUrl": "https://example.org/jobs/42",
     "aliases": [{ "source": "coi", "externalId": "123" }],
     "resumeFileId": 7
   }
   ```

3. Proceed only if `staged` is true. Use `attempt.resumeFile.path` and verify its
   `sha256`. Keep the returned `attemptId`. After interruption, recover it with
   `list_pending_applications`. Leave uncertain outcomes pending. Even
   `allowDuplicate` cannot override an unresolved attempt.
4. After confirming the outcome, call `resolve_application` with
   `{"attemptId":1,"sent":true}` or `sent:false` for a verified non-submission.
   A send uses the staged date unless you give `appliedOn`. Retrying the same
   resolution is safe. If an older client already recorded this send after staging,
   verify the matching application and PDF, then pass its `existingApplicationId`
   with `sent:true` to link it without a second journal entry.

## Duplicate detection

An earlier application is a _likely duplicate_, and blocks `record_application`, when it has the
same posting URL (tracking parameters stripped) or the same job board id, or when the same or a
similar company, or the same agency, posted a similar title. Titles are compared without
seniority words and with synonyms folded (engineer = developer). A match on company alone is
reported but doesn't block, so other roles at the same company stay visible.

## Database migrations

The schema is in `crates/core/migrations/`. To change it, add a new SQL file there and append it
to `MIGRATIONS` in `crates/core/src/migrations.rs`; never edit a migration that has already run.
Both binaries apply pending migrations when they open the database.
