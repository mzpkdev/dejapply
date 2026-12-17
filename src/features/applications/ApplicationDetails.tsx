import { useMutation } from "@tanstack/react-query";
import type { ReactNode } from "react";
import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";

import type { Application } from "../../bindings/Application.ts";
import { commands } from "../../lib/commands.ts";
import {
  employer,
  formatBytes,
  formatDate,
  formatSalary,
  workModeLabels,
} from "../../lib/format.ts";
import { Button, ErrorMessage, Icon } from "../../ui-toolkit/index.ts";
import { StatusBadge } from "./StatusBadge.tsx";
import { TimelineForm } from "./TimelineForm.tsx";

export function ApplicationDetails({ app }: { app: Application }) {
  const openPosting = useMutation({ mutationFn: () => commands.openPosting(app.id) });
  const openResume = useMutation({
    mutationFn: (resumeFileId: number) => commands.openResumeFile(resumeFileId),
  });
  const openError = openPosting.error ?? openResume.error;

  return (
    <>
      <header className="flex flex-col gap-2">
        <p className="font-semibold text-accent">{employer(app)}</p>
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="page-title">{app.title}</h1>
          <StatusBadge status={app.status} />
          <span className="text-xs text-zinc-500">since {formatDate(app.statusSince)}</span>
        </div>
      </header>

      <div className="grid items-start gap-9 min-[900px]:grid-cols-[minmax(0,1fr)_25rem]">
        <div className="flex min-w-0 flex-col gap-4 max-[900px]:contents">
          <dl className="grid grid-cols-2 gap-4 border-t border-zinc-200 pt-5 text-sm">
            <Fact label="Applied">{formatDate(app.appliedOn)}</Fact>
            <Fact label="Location">
              {[app.location, app.workMode && workModeLabels[app.workMode]]
                .filter(Boolean)
                .join(" · ") || "—"}
            </Fact>
            <Fact label="Source">
              {app.source ?? "—"}
              {app.externalId && <span className="text-zinc-400"> #{app.externalId}</span>}
              {app.postingUrl && (
                <Button
                  variant="link"
                  size="xs"
                  onClick={() => openPosting.mutate()}
                  className="ml-2 text-sm"
                >
                  Open posting <Icon name="arrowUpRight" />
                </Button>
              )}
            </Fact>
            <Fact label="CV sent">
              {app.resumeFile ? (
                <Button
                  variant="link"
                  size="xs"
                  onClick={() => openResume.mutate(app.resumeFile!.id)}
                  title={app.resumeFile.path}
                  className="text-left text-sm [overflow-wrap:anywhere]"
                >
                  {app.resumeFile.fileName}
                  <span className="block text-xs text-zinc-500">
                    {[app.resumeFile.label, formatBytes(app.resumeFile.sizeBytes)]
                      .filter(Boolean)
                      .join(" · ")}
                  </span>
                </Button>
              ) : (
                "—"
              )}
            </Fact>
            {app.salaries.length > 0 && (
              <Fact label="Salary">
                <ul>
                  {app.salaries.map((salary, index) => {
                    const { contract, amount } = formatSalary(salary);
                    return (
                      <li key={index}>
                        <span className="text-zinc-500">{contract}:</span> {amount}
                      </li>
                    );
                  })}
                </ul>
              </Fact>
            )}
          </dl>
          {openError && <ErrorMessage size="sm">{String(openError)}</ErrorMessage>}

          <div className="flex min-w-0 flex-col gap-4 max-[900px]:order-last">
            <Section title="Posting">
              {app.description ? (
                <article className="prose prose-sm max-w-none overflow-x-auto prose-zinc prose-headings:mt-5 prose-headings:mb-2 prose-headings:text-sm prose-headings:font-semibold">
                  <Markdown remarkPlugins={[remarkGfm]}>{app.description}</Markdown>
                </article>
              ) : (
                <p className="text-sm text-zinc-500">No posting text was saved.</p>
              )}
            </Section>
            {app.coverLetter && (
              <Section title="Cover letter">
                <p className="text-sm whitespace-pre-wrap text-zinc-700">{app.coverLetter}</p>
              </Section>
            )}
            {app.answers.length > 0 && (
              <Section title="Application form">
                <dl className="flex flex-col gap-3 text-sm">
                  {app.answers.map((answer, index) => (
                    <div key={index}>
                      <dt className="font-medium">{answer.question}</dt>
                      <dd className="whitespace-pre-wrap text-zinc-700">{answer.answer}</dd>
                    </div>
                  ))}
                </dl>
              </Section>
            )}
          </div>
        </div>
        <aside className="flex flex-col gap-4 border-t border-zinc-200 pt-5 min-[900px]:sticky min-[900px]:top-[calc(var(--header-height)+1rem)] min-[900px]:max-h-[calc(100vh-var(--header-height)-2rem)] min-[900px]:scroll-pane min-[900px]:pr-3">
          <h2 className="flex items-center gap-2 font-serif text-xl font-semibold">
            <Icon name="clock" className="size-5 text-accent" />
            Timeline
          </h2>
          <ol className="ml-1 flex flex-col gap-5 border-l border-zinc-200 pl-4">
            {app.timeline.toReversed().map((event) => (
              <li key={event.id} className="relative text-sm first:[&>span]:bg-accent">
                <span className="absolute top-1.5 -left-[21px] size-2 bg-zinc-300" />
                <div className="flex flex-wrap items-center gap-2">
                  <span className="text-xs text-zinc-500">{formatDate(event.occurredOn)}</span>
                  {event.status && <StatusBadge status={event.status} />}
                  {event.origin === "ui" && <span className="text-xs text-zinc-400">by you</span>}
                </div>
                {event.note && (
                  <p className="mt-0.5 whitespace-pre-wrap text-zinc-700">{event.note}</p>
                )}
              </li>
            ))}
          </ol>
          <TimelineForm applicationId={app.id} />
        </aside>
      </div>
    </>
  );
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div>
      <dt className="text-xs text-zinc-500">{label}</dt>
      <dd className="mt-0.5">{children}</dd>
    </div>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-2 border-t border-zinc-200 pt-5">
      <h2 className="font-serif text-xl font-semibold">{title}</h2>
      {children}
    </section>
  );
}
