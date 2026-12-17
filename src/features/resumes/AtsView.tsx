import { useQuery, useQueryClient } from "@tanstack/react-query";

import type { Resume } from "../../bindings/Resume.ts";
import { commands, keys } from "../../lib/commands.ts";
import { Button, ErrorMessage } from "../../ui-toolkit/index.ts";

export function AtsView({ resume }: { resume: Resume }) {
  const client = useQueryClient();
  const text = useQuery({
    queryKey: ["resume-ats", resume.id, resume.template, resume.content],
    queryFn: async () => {
      try {
        return await commands.resumeAtsText(resume.id);
      } finally {
        // Extraction can create an export even if reading the text then fails.
        void client.invalidateQueries({ queryKey: keys.resume(resume.id) });
      }
    },
    staleTime: Infinity,
    gcTime: 0,
    retry: false,
  });

  if (text.isPending) return <output className="text-sm text-zinc-500">Reading PDF text…</output>;
  if (text.isError)
    return (
      <div>
        <ErrorMessage role="alert">Couldn’t read PDF text. {String(text.error)}</ErrorMessage>
        <Button variant="link" size="sm" onClick={() => void text.refetch()}>
          Retry
        </Button>
      </div>
    );

  return (
    <section aria-label="Extracted PDF text" className="flex flex-col gap-3">
      {text.data.readingOrderWarning && (
        <output className="border-l-2 border-amber-700 bg-amber-50 px-3 py-2 text-sm text-zinc-800">
          <strong className="block font-semibold text-amber-700">Check the reading order</strong>
          {text.data.readingOrderWarning}
        </output>
      )}
      <p className="text-xs text-zinc-600">
        Déjà Apply reads the PDF in content order. Other parsers may read columns differently.
      </p>
      <pre className="border border-zinc-200 bg-white p-4 font-mono text-sm leading-relaxed wrap-anywhere whitespace-pre-wrap select-text">
        {text.data.text.trim() ? text.data.text : "No text found in this PDF."}
      </pre>
    </section>
  );
}
