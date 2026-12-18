use dejapply_core::{
    AppInfo, Application, ApplicationSummary, AtsText, Basics, JobBoard, ManualPosition, NewResume,
    NewTimelineEvent, Origin, PositionQuery, PositionResults, Profile, ProfileItem, ProfileSection,
    Resume, ResumeContent, ResumeFile, ResumeSummary, ResumeUpdate, SearchQuery, Store,
    TemplateInfo, TimelineEvent,
};
use serde::{Serialize, Serializer};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::AppState;

/// Errors cross to the frontend as their message string.
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error(transparent)]
    Core(#[from] dejapply_core::Error),
    #[error(transparent)]
    Opener(#[from] tauri_plugin_opener::Error),
    #[error("could not save the file: {0}")]
    Save(String),
    #[error("this application has no posting URL")]
    NoPostingUrl,
    #[error("store lock poisoned")]
    Poisoned,
}

impl Serialize for CommandError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

type CommandResult<T> = Result<T, CommandError>;

fn with_store<T>(
    state: &State<'_, AppState>,
    f: impl FnOnce(&mut Store) -> dejapply_core::Result<T>,
) -> CommandResult<T> {
    let mut store = state.store.lock().map_err(|_| CommandError::Poisoned)?;
    Ok(f(&mut store)?)
}

// Applications

#[tauri::command]
pub fn app_info(state: State<'_, AppState>) -> CommandResult<AppInfo> {
    with_store(&state, |store| store.info())
}

#[tauri::command]
pub fn search_applications(
    state: State<'_, AppState>,
    query: SearchQuery,
) -> CommandResult<Vec<ApplicationSummary>> {
    with_store(&state, |store| store.search(&query))
}

#[tauri::command]
pub fn get_application(state: State<'_, AppState>, id: i64) -> CommandResult<Application> {
    with_store(&state, |store| store.application(id))
}

/// The one edit the UI may make to an application: adding to its timeline.
#[tauri::command]
pub fn add_timeline_event(
    state: State<'_, AppState>,
    application_id: i64,
    event: NewTimelineEvent,
) -> CommandResult<TimelineEvent> {
    with_store(&state, |store| {
        store.add_timeline_event(application_id, event, Origin::Ui)
    })
}

/// Opens a stored resume file in the system's default viewer. The path comes from the
/// database, so the UI can't ask to open arbitrary files.
#[tauri::command]
pub fn open_resume_file(
    app: AppHandle,
    state: State<'_, AppState>,
    resume_file_id: i64,
) -> CommandResult<()> {
    let file = with_store(&state, |store| store.resume_file(resume_file_id))?;
    app.opener().open_path(file.path, None::<&str>)?;
    Ok(())
}

/// Opens an application's posting URL in the default browser.
#[tauri::command]
pub fn open_posting(
    app: AppHandle,
    state: State<'_, AppState>,
    application_id: i64,
) -> CommandResult<()> {
    let application = with_store(&state, |store| store.application(application_id))?;
    let url = application
        .posting_url
        .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
        .ok_or(CommandError::NoPostingUrl)?;
    app.opener().open_url(url, None::<&str>)?;
    Ok(())
}

// Profile

#[tauri::command]
pub fn get_profile(state: State<'_, AppState>) -> CommandResult<Profile> {
    with_store(&state, |store| store.profile())
}

#[tauri::command]
pub fn update_profile_basics(state: State<'_, AppState>, basics: Basics) -> CommandResult<Profile> {
    with_store(&state, |store| store.update_profile_basics(basics))
}

/// Adds the item when its id is 0, else replaces the item with that id.
#[tauri::command]
pub fn save_profile_item(
    state: State<'_, AppState>,
    item: ProfileItem,
) -> CommandResult<ProfileItem> {
    with_store(&state, |store| store.save_profile_item(item))
}

#[tauri::command]
pub fn delete_profile_item(
    state: State<'_, AppState>,
    section: ProfileSection,
    id: i64,
) -> CommandResult<()> {
    with_store(&state, |store| store.delete_profile_item(section, id))
}

/// Moves an item to position `to` (0-based) in its list.
#[tauri::command]
pub fn move_profile_item(
    state: State<'_, AppState>,
    section: ProfileSection,
    id: i64,
    to: usize,
) -> CommandResult<()> {
    with_store(&state, |store| store.move_profile_item(section, id, to))
}

// Resumes

#[tauri::command]
pub fn list_resumes(state: State<'_, AppState>) -> CommandResult<Vec<ResumeSummary>> {
    with_store(&state, |store| store.list_resumes())
}

#[tauri::command]
pub fn get_resume(state: State<'_, AppState>, id: i64) -> CommandResult<Resume> {
    with_store(&state, |store| store.resume(id))
}

/// Without content, the new resume is a full copy of the profile.
#[tauri::command]
pub fn create_resume(state: State<'_, AppState>, resume: NewResume) -> CommandResult<Resume> {
    with_store(&state, |store| store.create_resume(resume))
}

#[tauri::command]
pub fn update_resume(
    state: State<'_, AppState>,
    id: i64,
    update: ResumeUpdate,
) -> CommandResult<Resume> {
    with_store(&state, |store| store.update_resume(id, update))
}

#[tauri::command]
pub fn delete_resume(state: State<'_, AppState>, id: i64) -> CommandResult<()> {
    with_store(&state, |store| store.delete_resume(id))
}

/// Everything printable in the profile, shaped as resume content: for resetting a resume or
/// picking entries to add to it.
#[tauri::command]
pub fn profile_resume_content(state: State<'_, AppState>) -> CommandResult<ResumeContent> {
    with_store(&state, |store| {
        Ok(ResumeContent::from_profile(&store.profile()?))
    })
}

#[tauri::command]
pub fn list_templates(state: State<'_, AppState>) -> CommandResult<Vec<TemplateInfo>> {
    with_store(&state, |store| store.list_templates())
}

/// Renders content (saved or not) with a template, as a full HTML document for a preview.
#[tauri::command]
pub fn render_resume_preview(
    state: State<'_, AppState>,
    content: ResumeContent,
    template: String,
) -> CommandResult<String> {
    with_store(&state, |store| store.render_resume(&content, &template))
}

/// Exports the saved resume to PDF and stores it. Async so the window stays responsive
/// while the browser renders.
#[tauri::command]
pub async fn export_resume_pdf(state: State<'_, AppState>, id: i64) -> CommandResult<ResumeFile> {
    with_store(&state, |store| store.export_resume_pdf(id))
}

/// Text extracted from the saved resume's PDF in parser reading order.
#[tauri::command]
pub async fn resume_ats_text(state: State<'_, AppState>, id: i64) -> CommandResult<AtsText> {
    with_store(&state, |store| store.resume_ats_text(id))
}

/// Exports the saved resume, then asks where to save a copy. Returns the chosen path, or
/// nothing when the dialog is cancelled (the export is stored either way).
#[tauri::command]
pub async fn save_resume_pdf(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
) -> CommandResult<Option<String>> {
    let file = with_store(&state, |store| store.export_resume_pdf(id))?;
    let Some(target) = app
        .dialog()
        .file()
        .set_file_name(&file.file_name)
        .add_filter("PDF", &["pdf"])
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let target = target
        .into_path()
        .map_err(|err| CommandError::Save(err.to_string()))?;
    std::fs::copy(&file.path, &target).map_err(|err| CommandError::Save(err.to_string()))?;
    Ok(Some(target.display().to_string()))
}

// Available positions

#[tauri::command]
pub fn add_position(state: State<'_, AppState>, position: ManualPosition) -> CommandResult<i64> {
    with_store(&state, |store| store.add_position(position))
}

#[tauri::command]
pub async fn sync_positions(
    state: State<'_, AppState>,
    board: JobBoard,
    keyword: String,
    remote: bool,
    page: u32,
    background: bool,
) -> Result<(), String> {
    if background
        && !with_store(&state, |store| store.board_due(board)).map_err(|e| e.to_string())?
    {
        return Ok(());
    }
    // Never hold the journal lock while waiting for a website.
    let pages = if background {
        1
    } else {
        dejapply_scraping::DEFAULT_PAGES
    };
    dejapply_scraping::crawl(board, &keyword, remote, page, pages, |number, results| {
        with_store(&state, |store| {
            store.save_positions(board, &keyword, remote, number, results)
        })
        .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn list_positions(
    state: State<'_, AppState>,
    query: PositionQuery,
) -> CommandResult<PositionResults> {
    with_store(&state, |store| store.positions(&query))
}

#[tauri::command]
pub fn dismiss_position(state: State<'_, AppState>, id: i64, dismissed: bool) -> CommandResult<()> {
    with_store(&state, |store| store.dismiss_position(id, dismissed))
}

#[tauri::command]
pub fn open_position(app: AppHandle, board: JobBoard, slug: String) -> CommandResult<()> {
    let url = board.posting_url(&slug).ok_or(CommandError::NoPostingUrl)?;
    app.opener().open_url(url, None::<&str>)?;
    Ok(())
}
