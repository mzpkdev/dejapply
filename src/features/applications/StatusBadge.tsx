import type { Status } from "../../bindings/Status.ts";
import { statusLabels, statusStyles } from "../../lib/format.ts";
import { Badge } from "../../ui-toolkit/index.ts";

export function StatusBadge({ status, className }: { status: Status; className?: string }) {
  return (
    <Badge className={`${statusStyles[status]} ${className ?? ""}`}>
      <span aria-hidden="true" className="mr-1.5 size-1.5 rounded-full bg-current" />{" "}
      {statusLabels[status]}
    </Badge>
  );
}
