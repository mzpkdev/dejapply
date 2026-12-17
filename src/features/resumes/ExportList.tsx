import { useMutation } from "@tanstack/react-query";

import type { ResumeFile } from "../../bindings/ResumeFile.ts";
import { commands } from "../../lib/commands.ts";
import { formatBytes, formatTimestamp } from "../../lib/format.ts";
import { Button, ErrorMessage, Icon } from "../../ui-toolkit/index.ts";

export function ExportList({ files }: { files: ResumeFile[] }) {
  const open = useMutation({ mutationFn: (fileId: number) => commands.openResumeFile(fileId) });
  return (
    <section
      id="resume-exports"
      aria-label="Exports"
      className="flex flex-col gap-2 border-t border-zinc-200 pt-4"
    >
      <h2 className="text-sm font-semibold tracking-tight">Exports ({files.length})</h2>
      {open.isError && <ErrorMessage size="xs">{String(open.error)}</ErrorMessage>}
      {files.length === 0 ? (
        <p className="text-sm text-zinc-400">No PDFs exported yet.</p>
      ) : (
        <ul className="divide-y divide-zinc-100 border-t border-zinc-200 text-sm">
          {files.map((file) => (
            <li key={file.id} className="flex items-center justify-between gap-3 px-3 py-2">
              <span className="min-w-0 truncate" title={file.path}>
                {file.fileName}{" "}
                <span className="text-xs text-zinc-500">
                  {formatTimestamp(file.createdAt)} · {formatBytes(file.sizeBytes)}
                </span>
              </span>
              <Button
                onClick={() => open.mutate(file.id)}
                className="shrink-0"
                variant="link"
                size="xs"
              >
                Open <Icon name="arrowUpRight" />
              </Button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
