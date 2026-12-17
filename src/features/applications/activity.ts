import type { ApplicationSummary } from "../../bindings/ApplicationSummary.ts";
import type { Status } from "../../bindings/Status.ts";

export const searchLimit = 500;

export function countByStatus(apps: Pick<ApplicationSummary, "status">[]) {
  const counts = new Map<Status, number>();
  for (const { status } of apps) {
    counts.set(status, (counts.get(status) ?? 0) + 1);
  }
  return counts;
}
