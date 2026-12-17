import type { ApplicationSummary } from "../../bindings/ApplicationSummary.ts";
import type { Status } from "../../bindings/Status.ts";

export const searchLimit = 500;

/** Date-only values. Step through calendar dates without crossing a local DST boundary. */
export function activity(apps: Pick<ApplicationSummary, "appliedOn" | "status">[], today: string) {
  const counts = new Map<Status, number>();
  const byDate = new Map<string, number>();
  for (const app of apps) {
    counts.set(app.status, (counts.get(app.status) ?? 0) + 1);
    byDate.set(app.appliedOn, (byDate.get(app.appliedOn) ?? 0) + 1);
  }
  const end = new Date(today);
  const days = Array.from({ length: 7 }, (_, i) => {
    const date = new Date(end);
    date.setUTCDate(end.getUTCDate() - 6 + i);
    const key = date.toISOString().slice(0, 10);
    return { date: key, count: byDate.get(key) ?? 0 };
  });
  return { counts, days, sent: days.reduce((sum, day) => sum + day.count, 0) };
}
