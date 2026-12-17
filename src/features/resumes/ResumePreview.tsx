import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useMemo } from "react";

import type { ResumeContent } from "../../bindings/ResumeContent.ts";
import { commands } from "../../lib/commands.ts";
import { useDebounced } from "../../lib/useDebounced.ts";
import { ErrorMessage, ScaledFrame } from "../../ui-toolkit/index.ts";

/** Live preview of unsaved content, rendered by the backend and scaled to fit the column. */
export function ResumePreview({ content, template }: { content: ResumeContent; template: string }) {
  const input = useMemo(() => ({ content, template }), [content, template]);
  const request = useDebounced(input, 300);
  const html = useQuery({
    queryKey: ["resume-preview", request.template, request.content],
    queryFn: () => commands.renderResumePreview(request.content, request.template),
    placeholderData: keepPreviousData,
    gcTime: 0,
    retry: false,
  });

  return (
    <div className="flex flex-col gap-2">
      {html.isError && (
        <ErrorMessage role="alert" size="xs">
          Preview failed: {String(html.error)}
        </ErrorMessage>
      )}
      {html.data !== undefined && <ScaledFrame html={html.data} title="Resume preview" />}
      {html.isPending && (
        <p className="rounded-md border border-zinc-200 bg-zinc-100 p-6 text-sm text-zinc-500">
          Rendering…
        </p>
      )}
    </div>
  );
}
