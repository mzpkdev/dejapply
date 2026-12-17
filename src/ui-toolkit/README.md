# UI toolkit

Import shared UI from `ui-toolkit/index.ts` in features and routes. Keep application models, queries,
mutations and domain-specific copy in `src/features`. Pass values and callbacks into the toolkit.

| Tier          | Responsibility                                  | Examples                                                                                                                      |
| ------------- | ----------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `primitives/` | Individual controls and display elements        | `Button`, `Input`, `Textarea`, `Field`, `Select`, `Badge`, `ErrorMessage`                                                     |
| `compounds/`  | Controls composed from Ark parts and primitives | `TextField`, `TextAreaField`, `TagsField`, `ChipGroup`, `ConfirmButton`, `ConfirmDialog`, `RowControls`, `SortableListEditor` |
| `widgets/`    | Reusable page and application UI                | `PageHeader`, `EmptyState`, `ScaledFrame`, `ToastHost`, `UnsavedChangesDialog`                                                |

Components can import peers, lower tiers, local helpers (`cn.ts` and `list.ts`) and external
packages. Use relative imports internally to avoid cycles through the public entry point.
The entry point also re-exports Ark's unstyled `Collapsible` parts for custom layouts.

## Conventions

- Use [Ark UI for React](https://ark-ui.com/llms-react.txt) for labels, focus, keyboard interaction
  and state. Style parts with Tailwind utilities such as `data-highlighted:bg-zinc-100` and
  `data-[state=checked]:font-medium`. Merge class overrides with `cn`.
- Use `Button` for actions. Its default is a secondary button with `type="button"`. Set
  `type="submit"` explicitly for form submission. Add variants to `primitives/button-variants.ts`.
- Give controls a label. Use `hideLabel` for a visually hidden label. In `Select`, use
  `emptyLabel` for a selectable empty option and `placeholder` for a prompt.
- Use `ConfirmButton` for a triggered action or a controlled `ConfirmDialog` for a pending decision.
  Both use Ark's [alert dialog](https://ark-ui.com/react/docs/components/dialog) with Cancel first.
- Mount `ToastHost` once at the root and call `toaster.success({ title, description })` for feedback.
- Export new components from `index.ts`. Put pure logic in a sibling TypeScript module and
  cover it with a colocated `*.test.ts` file.

Run `pnpm typecheck`, `pnpm exec oxlint`, `pnpm exec oxfmt --check` and `pnpm exec vitest run`.
