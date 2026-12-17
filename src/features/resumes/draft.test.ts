import { expect, test } from "vitest";

import { editBasics, editDraft, type Draft } from "./draft.ts";

const base: Draft = {
  name: "Example",
  template: "classic",
  content: {
    basics: {
      name: "",
      headline: "Engineer",
      email: "",
      phone: "",
      location: "",
      links: [],
      summary: "",
      footerNote: "",
    },
    experience: [],
    projects: [],
    education: [],
    skills: [],
    certifications: [],
    languages: [],
    customSections: [],
  },
};

test.each(["EngineerX", "Staff Rust Engineer"])(
  "first headline input survives a batched update: %s",
  (headline) => {
    const changeHeadline = editDraft(base, editBasics({ headline }));
    const first = changeHeadline(null);
    const next = editDraft(base, {})(first);
    expect(next.content.basics.headline).toBe(headline);
    expect(base.content.basics.headline).toBe("Engineer");
  },
);

test("nested changes build on the latest draft without mutating an in-flight save", () => {
  const saving = editDraft(base, { name: "Renamed" })(null);
  const typed = editDraft(base, editBasics({ headline: "EngineerX" }))(saving);
  const latest = editDraft(base, editBasics({ location: "Warsaw" }))(typed);
  expect(latest.name).toBe("Renamed");
  expect(latest.content.basics).toMatchObject({ headline: "EngineerX", location: "Warsaw" });
  expect(saving.content.basics.headline).toBe("Engineer");
  expect(latest).not.toBe(saving);
});
