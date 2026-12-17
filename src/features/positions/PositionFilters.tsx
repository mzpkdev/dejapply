import type { PayPeriod } from "../../bindings/PayPeriod.ts";
import type { PositionQuery } from "../../bindings/PositionQuery.ts";
import { contractLabels, workModeLabels } from "../../lib/format.ts";
import { Field, Input, Select, TextField } from "../../ui-toolkit/index.ts";

export type Filters = Omit<PositionQuery, "keyword" | "board" | "view" | "limit">;

export const initialFilters: Filters = {
  city: "",
  company: "",
  skill: "",
  seniority: "",
  workMode: null,
  contract: null,
  salaryOnly: false,
  minimumPln: null,
  payPeriod: "month",
};

const periods = {
  month: "Month",
  hour: "Hour",
  day: "Day",
  year: "Year",
} satisfies Record<PayPeriod, string>;

const levels = {
  trainee: "Trainee",
  junior: "Junior",
  mid: "Mid",
  senior: "Senior",
  expert: "Expert",
  lead: "Lead",
  manager: "Manager",
  c_level: "C-level",
};

function options(labels: Record<string, string>) {
  return Object.entries(labels).map(([value, label]) => ({ value, label }));
}

function keyOf<T extends object>(labels: T, value: string): value is keyof T & string {
  return Object.hasOwn(labels, value);
}

export function activeFilters(f: Filters) {
  return [
    f.city.trim(),
    f.company.trim(),
    f.skill.trim(),
    keyOf(levels, f.seniority) && levels[f.seniority],
    f.workMode && workModeLabels[f.workMode],
    f.contract && contractLabels[f.contract],
    f.minimumPln !== null
      ? `≥ ${f.minimumPln.toLocaleString()} PLN / ${f.payPeriod}`
      : f.salaryOnly && "Disclosed pay",
  ].filter(Boolean);
}

export function PositionFilters({
  filters: f,
  update,
}: {
  filters: Filters;
  update: (patch: Partial<Filters>) => void;
}) {
  return (
    <fieldset
      id="position-filters"
      className="grid min-w-0 grid-cols-2 gap-x-6 gap-y-3 border-b border-zinc-200 pt-3 pb-5 min-[920px]:grid-cols-4"
    >
      <legend className="sr-only">Filter saved positions</legend>
      <TextField
        label="City"
        placeholder="Any city"
        value={f.city}
        onChange={(city) => update({ city })}
      />
      <TextField
        label="Company"
        placeholder="Any company"
        value={f.company}
        onChange={(company) => update({ company })}
      />
      <TextField
        label="Skill"
        hint="(exact match)"
        placeholder="e.g. TypeScript"
        value={f.skill}
        onChange={(skill) => update({ skill })}
      />
      <Select
        label="Seniority"
        emptyLabel="All levels"
        options={options(levels)}
        value={f.seniority}
        onChange={(seniority) => update({ seniority })}
      />
      <Select
        label="Work mode"
        emptyLabel="All work modes"
        options={options(workModeLabels)}
        value={f.workMode ?? ""}
        onChange={(v) => update({ workMode: keyOf(workModeLabels, v) ? v : null })}
      />
      <Select
        label="Contract"
        emptyLabel="All contracts"
        options={options(contractLabels)}
        value={f.contract ?? ""}
        onChange={(v) => update({ contract: keyOf(contractLabels, v) ? v : null })}
      />
      <Select
        label="Salary"
        emptyLabel="Any salary"
        options={[{ value: "paid", label: "Disclosed only" }]}
        value={f.salaryOnly || f.minimumPln !== null ? "paid" : ""}
        onChange={(v) => update(v ? { salaryOnly: true } : { salaryOnly: false, minimumPln: null })}
      />
      <div className="grid grid-cols-2 items-end gap-2">
        <Field label="Reaches (PLN)">
          <Input
            placeholder="Any"
            inputMode="numeric"
            maxLength={9}
            value={f.minimumPln ?? ""}
            onChange={(e) => {
              const value = e.target.value.trim();
              if (/^\d*$/.test(value)) update({ minimumPln: value ? Number(value) : null });
            }}
          />
        </Field>
        <Select
          label="Pay period"
          options={options(periods)}
          value={f.payPeriod ?? "month"}
          onChange={(v) => {
            if (keyOf(periods, v)) update({ payPeriod: v });
          }}
        />
      </div>
    </fieldset>
  );
}
