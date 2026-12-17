import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";

import {
  BasicsForm,
  ProfileOutline,
  ExperienceSection,
  ProjectSection,
  SkillSection,
  EducationSection,
  CertificationSection,
  LanguageSection,
} from "../features/profile/index.ts";
import { DraftGuard } from "../features/shared/DraftGuard.tsx";
import { commands, keys } from "../lib/commands.ts";
import { ErrorMessage, PageHeader } from "../ui-toolkit/index.ts";

export const Route = createFileRoute("/profile")({
  component: ProfilePage,
});

function ProfilePage() {
  const profile = useQuery({ queryKey: keys.profile, queryFn: commands.getProfile });
  const data = profile.data;

  return (
    <main className="mx-auto flex max-w-6xl flex-col gap-6 px-6 py-6">
      <PageHeader
        title="Profile"
        description={
          data && !data.basics.name.trim()
            ? "Start with your name and a few highlights. You can draw on them in every resume."
            : "Keep your full story here. Private notes help with tailoring and never appear on a resume."
        }
      />
      {profile.isPending && <p className="text-sm text-zinc-500">Loading…</p>}
      {profile.isError && <ErrorMessage>{String(profile.error)}</ErrorMessage>}
      {data && (
        <DraftGuard>
          <div className="grid items-start gap-4 lg:grid-cols-[13rem_minmax(0,1fr)] lg:gap-8">
            <ProfileOutline profile={data} />
            <div className="flex min-w-0 flex-col gap-5">
              <BasicsForm basics={data.basics} />
              <ExperienceSection items={data.experience} />
              <ProjectSection items={data.projects} />
              <SkillSection items={data.skills} />
              <EducationSection items={data.education} />
              <CertificationSection items={data.certifications} />
              <LanguageSection items={data.languages} />
            </div>
          </div>
        </DraftGuard>
      )}
    </main>
  );
}
