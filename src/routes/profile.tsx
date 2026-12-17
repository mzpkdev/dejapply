import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";

import {
  BasicsForm,
  CustomSections,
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
    <main className="page-width flex flex-col gap-8 page-spacing">
      <PageHeader
        title="Profile"
        description={
          data && !data.basics.name.trim()
            ? "Start with your name and a few highlights. You can draw on them in every CV."
            : "Keep your full story here. Private notes help with tailoring and never appear on a CV."
        }
      />
      {profile.isPending && <p className="text-sm text-zinc-500">Loading…</p>}
      {profile.isError && <ErrorMessage>{String(profile.error)}</ErrorMessage>}
      {data && (
        <DraftGuard>
          <div className="grid items-start gap-4 lg:grid-cols-[13rem_minmax(0,1fr)] lg:gap-8">
            <ProfileOutline profile={data} />
            <div className="flex min-w-0 flex-col gap-10">
              <BasicsForm basics={data.basics} />
              <ExperienceSection items={data.experience} />
              <ProjectSection items={data.projects} />
              <SkillSection items={data.skills} />
              <EducationSection items={data.education} />
              <CertificationSection items={data.certifications} />
              <LanguageSection items={data.languages} />
              <CustomSections items={data.customSections} />
            </div>
          </div>
        </DraftGuard>
      )}
    </main>
  );
}
