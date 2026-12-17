import type { Profile } from "../../bindings/Profile.ts";
import { Button } from "../../ui-toolkit/index.ts";

export function ProfileOutline({ profile }: { profile: Profile }) {
  const sections = [
    { id: "basics", label: "Basics" },
    { id: "experience", label: "Experience", count: profile.experience.length },
    { id: "project", label: "Projects", count: profile.projects.length },
    { id: "skill", label: "Skills", count: profile.skills.length },
    { id: "education", label: "Education", count: profile.education.length },
    { id: "certification", label: "Certifications", count: profile.certifications.length },
    { id: "language", label: "Languages", count: profile.languages.length },
    { id: "customSection", label: "Custom sections", count: profile.customSections.length },
  ];
  return (
    <nav
      aria-label="Profile sections"
      className="sticky top-(--header-height) z-5 flex flex-wrap gap-1 bg-paper py-2 lg:top-[calc(var(--header-height)+1rem)] lg:max-h-[calc(100vh-var(--header-height)-2rem)] lg:scroll-pane lg:flex-col lg:flex-nowrap lg:py-0 lg:pr-2"
    >
      <div className="mb-3 hidden items-center gap-3 px-2 lg:flex">
        <span className="truncate text-sm font-semibold">
          {profile.basics.name || "Your profile"}
        </span>
      </div>
      {sections.map(({ id, label, count }) => (
        <Button
          key={id}
          variant="ghost"
          className="flex items-center justify-between gap-2 px-2 text-xs text-zinc-600 hover:bg-zinc-100 lg:py-2.5 lg:text-sm"
          onClick={() => {
            const section = document.getElementById(id);
            section?.focus({ preventScroll: true });
            section?.scrollIntoView({ block: "start" });
          }}
        >
          {label}
          {count !== undefined && (
            <span className="hidden text-xs text-zinc-500 tabular-nums lg:inline">{count}</span>
          )}
        </Button>
      ))}
    </nav>
  );
}
