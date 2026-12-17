import type { Contract } from "../bindings/Contract.ts";
import type { PayPeriod } from "../bindings/PayPeriod.ts";
import type { SalaryRange } from "../bindings/SalaryRange.ts";
import type { SkillLevel } from "../bindings/SkillLevel.ts";
import type { Status } from "../bindings/Status.ts";
import type { WorkMode } from "../bindings/WorkMode.ts";

export const statusLabels = {
  applied: "Applied",
  screening: "Screening",
  interviewing: "Interviewing",
  offer: "Offer",
  rejected: "Rejected",
  withdrawn: "Withdrawn",
  no_response: "No response",
} satisfies Record<Status, string>;

export function isStatus(value: unknown): value is Status {
  return typeof value === "string" && Object.hasOwn(statusLabels, value);
}

export const statuses: Status[] = Object.keys(statusLabels).filter(isStatus);

export const statusStyles = {
  applied: "text-accent",
  screening: "text-plum",
  interviewing: "text-sage",
  offer: "text-accent font-semibold",
  rejected: "text-zinc-500 font-normal",
  withdrawn: "text-zinc-500 font-normal",
  no_response: "text-zinc-500 font-normal",
} satisfies Record<Status, string>;

export const workModeLabels = {
  remote: "Remote",
  hybrid: "Hybrid",
  onsite: "On-site",
} satisfies Record<WorkMode, string>;

export const contractLabels = {
  b2b: "B2B",
  employment: "Employment (UoP)",
  mandate: "Mandate (UZ/UoD)",
  other: "Other",
} satisfies Record<Contract, string>;

export const skillLevelLabels = {
  beginner: "Beginner",
  intermediate: "Intermediate",
  advanced: "Advanced",
  expert: "Expert",
} satisfies Record<SkillLevel, string>;

const periodLabels = {
  hour: "h",
  day: "day",
  month: "month",
  year: "year",
} satisfies Record<PayPeriod, string>;

const numberFormat = new Intl.NumberFormat(undefined, { maximumFractionDigits: 0 });

export function formatSalary({ contract, min, max, currency, period }: SalaryRange) {
  const amount =
    min != null && min === max
      ? numberFormat.format(min)
      : min != null && max != null
        ? `${numberFormat.format(min)}–${numberFormat.format(max)}`
        : min != null
          ? `from ${numberFormat.format(min)}`
          : max != null
            ? `up to ${numberFormat.format(max)}`
            : "undisclosed";
  return {
    contract: contractLabels[contract],
    amount: `${amount} ${currency} / ${periodLabels[period]}`,
  };
}

/** "Acme · via Hays", "Hays (employer not named)". */
export function employer({ company, agency }: { company: string | null; agency: string | null }) {
  if (company && agency) return `${company} · via ${agency}`;
  if (company) return company;
  return `${agency} (employer not named)`;
}

const dateFormat = new Intl.DateTimeFormat(undefined, { dateStyle: "medium" });

/** Formats a YYYY-MM-DD date without shifting it across time zones. */
export function formatDate(date: string) {
  const [year = 0, month = 1, day = 1] = date.split("-").map(Number);
  return dateFormat.format(new Date(year, month - 1, day));
}

const shortDate = new Intl.DateTimeFormat("en-GB", {
  day: "numeric",
  month: "short",
  timeZone: "UTC",
});
const pastDate = new Intl.DateTimeFormat("en-GB", {
  day: "numeric",
  month: "short",
  year: "numeric",
  timeZone: "UTC",
});

/** Keep older applications distinguishable while scanning recent ones. */
export function formatListDate(date: string, currentDay: string) {
  const format = date.slice(0, 4) === currentDay.slice(0, 4) ? shortDate : pastDate;
  return format.format(new Date(date));
}

export function formatBytes(bytes: number) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

const pad = (n: number) => String(n).padStart(2, "0");

/** Today in local time as YYYY-MM-DD. */
export function today() {
  const now = new Date();
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

/** "2021-03 – present", "2019 – 2022", "2020". Empty when there is no start. */
export function formatRange(start: string | null, end: string | null) {
  if (!start) return end ?? "";
  if (end === start) return start;
  return `${start} – ${end ?? "present"}`;
}

/** Formats an RFC 3339 / ISO timestamp as a local date. */
export function formatTimestamp(timestamp: string) {
  const date = new Date(timestamp);
  return Number.isNaN(date.getTime()) ? timestamp : dateFormat.format(date);
}
