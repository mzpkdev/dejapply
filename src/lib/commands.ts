import { invoke } from "@tauri-apps/api/core";

import type { AppInfo } from "../bindings/AppInfo.ts";
import type { Application } from "../bindings/Application.ts";
import type { ApplicationSummary } from "../bindings/ApplicationSummary.ts";
import type { AtsText } from "../bindings/AtsText.ts";
import type { Basics } from "../bindings/Basics.ts";
import type { JobBoard } from "../bindings/JobBoard.ts";
import type { ManualPosition } from "../bindings/ManualPosition.ts";
import type { NewResume } from "../bindings/NewResume.ts";
import type { NewTimelineEvent } from "../bindings/NewTimelineEvent.ts";
import type { Position } from "../bindings/Position.ts";
import type { PositionQuery } from "../bindings/PositionQuery.ts";
import type { PositionResults } from "../bindings/PositionResults.ts";
import type { Profile } from "../bindings/Profile.ts";
import type { ProfileItem } from "../bindings/ProfileItem.ts";
import type { ProfileSection } from "../bindings/ProfileSection.ts";
import type { Resume } from "../bindings/Resume.ts";
import type { ResumeContent } from "../bindings/ResumeContent.ts";
import type { ResumeFile } from "../bindings/ResumeFile.ts";
import type { ResumeSummary } from "../bindings/ResumeSummary.ts";
import type { ResumeUpdate } from "../bindings/ResumeUpdate.ts";
import type { SearchQuery } from "../bindings/SearchQuery.ts";
import type { TemplateInfo } from "../bindings/TemplateInfo.ts";
import type { TimelineEvent } from "../bindings/TimelineEvent.ts";

// Typed wrappers for the Rust commands in src-tauri/src/commands.rs.
// Types in src/bindings are generated from Rust with `pnpm bindings`.
// Every command rejects with the error message as a string.
export const commands = {
  appInfo: () => invoke<AppInfo>("app_info"),

  addPosition: (position: ManualPosition) => invoke<number>("add_position", { position }),
  listPositions: (query: PositionQuery) => invoke<PositionResults>("list_positions", { query }),
  syncPositions: (
    board: JobBoard,
    keyword: string,
    remote: boolean,
    page: number,
    background: boolean,
  ) => invoke<void>("sync_positions", { board, keyword, remote, page, background }),
  dismissPosition: (id: number, dismissed: boolean) =>
    invoke<void>("dismiss_position", { id, dismissed }),
  openPosition: ({ board, slug }: Position) => invoke<void>("open_position", { board, slug }),

  // Applications (read-only, except adding timeline entries)
  searchApplications: (query: SearchQuery) =>
    invoke<ApplicationSummary[]>("search_applications", { query }),
  getApplication: (id: number) => invoke<Application>("get_application", { id }),
  addTimelineEvent: (applicationId: number, event: NewTimelineEvent) =>
    invoke<TimelineEvent>("add_timeline_event", { applicationId, event }),
  openResumeFile: (resumeFileId: number) => invoke<void>("open_resume_file", { resumeFileId }),
  openPosting: (applicationId: number) => invoke<void>("open_posting", { applicationId }),

  // Profile: the source of truth resumes are built from
  getProfile: () => invoke<Profile>("get_profile"),
  updateProfileBasics: (basics: Basics) => invoke<Profile>("update_profile_basics", { basics }),
  /** Adds the item when its id is 0, else replaces the item with that id. */
  saveProfileItem: (item: ProfileItem) => invoke<ProfileItem>("save_profile_item", { item }),
  deleteProfileItem: (section: ProfileSection, id: number) =>
    invoke<void>("delete_profile_item", { section, id }),
  /** Moves an item to position `to` (0-based) in its list. */
  moveProfileItem: (section: ProfileSection, id: number, to: number) =>
    invoke<void>("move_profile_item", { section, id, to }),

  // Resumes: tailored copies of profile content, rendered with a template
  listResumes: () => invoke<ResumeSummary[]>("list_resumes"),
  getResume: (id: number) => invoke<Resume>("get_resume", { id }),
  /** Without content, the new resume is a full copy of the profile. */
  createResume: (resume: NewResume) => invoke<Resume>("create_resume", { resume }),
  updateResume: (id: number, update: ResumeUpdate) =>
    invoke<Resume>("update_resume", { id, update }),
  deleteResume: (id: number) => invoke<void>("delete_resume", { id }),
  /** Everything printable in the profile, shaped as resume content. */
  profileResumeContent: () => invoke<ResumeContent>("profile_resume_content"),
  listTemplates: () => invoke<TemplateInfo[]>("list_templates"),
  /** Full HTML document for a preview iframe; works on unsaved content. */
  renderResumePreview: (content: ResumeContent, template: string) =>
    invoke<string>("render_resume_preview", { content, template }),
  /** Exports the saved resume to PDF and stores it among its exports. */
  exportResumePdf: (id: number) => invoke<ResumeFile>("export_resume_pdf", { id }),
  resumeAtsText: (id: number) => invoke<AtsText>("resume_ats_text", { id }),
  /** Exports, then asks where to save a copy. Resolves to the path, or null if cancelled. */
  saveResumePdf: (id: number) => invoke<string | null>("save_resume_pdf", { id }),
};

/** Query keys, so mutations can invalidate exactly what they change. */
export const keys = {
  applications: ["applications"] as const,
  search: (query: SearchQuery) => ["applications", "search", query] as const,
  application: (id: number) => ["applications", id] as const,
  profile: ["profile"] as const,
  resumes: ["resumes"] as const,
  resume: (id: number) => ["resumes", id] as const,
  templates: ["templates"] as const,
};
