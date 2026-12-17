import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { Button, ConfirmButton, Select, TextField, TagsField, ChipGroup } from "./index.ts";

const noop = () => {};

test("actions in forms only submit when explicitly requested", () => {
  const html = renderToStaticMarkup(
    <form>
      <Button>Move</Button>
      <ConfirmButton title="Delete?" onConfirm={noop}>
        Delete
      </ConfirmButton>
      <Button type="submit">Save</Button>
    </form>,
  );
  expect(html).toMatch(/<button[^>]*type="button"[^>]*>Move/);
  expect(html).toMatch(/<button[^>]*type="button"[^>]*>Delete/);
  expect(html).toContain('aria-haspopup="dialog"');
  expect(html).toMatch(/<button[^>]*type="submit"[^>]*>Save/);
});

test("visually hidden labels remain associated with required inputs", () => {
  const html = renderToStaticMarkup(
    <TextField label="Name" hideLabel required value="" onChange={noop} />,
  );
  const id = /<label[^>]*for="([^"]+)"/.exec(html)?.[1];
  expect(id).toBeTruthy();
  expect(html).toContain("sr-only");
  expect(html).toContain("Name");
  const input = /<input[^>]*>/.exec(html)?.[0];
  expect(input).toContain(`id="${id}"`);
  expect(input).toContain('required=""');
});

test("a select distinguishes a selectable empty option from a prompt", () => {
  const props = {
    label: "Choice",
    value: "",
    options: [{ value: "x", label: "One" }],
    onChange: noop,
  };
  const empty = renderToStaticMarkup(<Select {...props} emptyLabel="None" />);
  const prompt = renderToStaticMarkup(<Select {...props} placeholder="Choose" />);
  expect(empty).toContain(">None</span>");
  expect(prompt).toContain(">Choose</span>");
  expect(prompt).not.toContain(">Choose</option>");
});

test("controlled chips and tags expose the selected value and individual remove actions", () => {
  const html = renderToStaticMarkup(
    <>
      <ChipGroup
        label="Filter"
        value="b"
        options={[
          { value: "a", label: "A" },
          { value: "b", label: "B", count: 5 },
        ]}
        onChange={noop}
      />
      <TagsField label="Tags" value={["One", "Two"]} onChange={noop} />
    </>,
  );
  expect(html).toMatch(/<input(?=[^>]*value="b")(?=[^>]*checked="")[^>]*>/);
  expect(html).toMatch(/>B<span[^>]*>5<\/span>/);
  expect(html).toContain('aria-label="Remove One"');
  expect(html).toContain('aria-label="Remove Two"');
});
