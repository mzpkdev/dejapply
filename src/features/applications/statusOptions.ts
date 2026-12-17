import { statusLabels, statuses } from "../../lib/format.ts";
export const statusOptions = statuses.map((value) => ({ value, label: statusLabels[value] }));
