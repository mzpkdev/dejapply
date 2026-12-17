import type { Status } from "../../bindings/Status.ts";
import { statusLabels, statuses } from "../../lib/format.ts";

function statusOption(value: Status) {
  return { value, label: statusLabels[value] };
}

export const statusOptions = statuses.map(statusOption);

// Keep common outcomes close to All without moving filters as counts change.
const filterOrder: Status[] = [
  "applied",
  "no_response",
  "rejected",
  "screening",
  "interviewing",
  "withdrawn",
  "offer",
];
export const statusFilters = filterOrder.map(statusOption);
