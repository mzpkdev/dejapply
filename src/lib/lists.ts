/** Finds the key of `labels` equal to `value`, for narrowing a select value. */
export function pickKey<T extends string>(labels: Record<T, string>, value: string): T | null {
  return Object.keys(labels).find((key): key is T => key === value) ?? null;
}

/** Empty or whitespace-only text becomes null, for optional fields. */
export function blankToNull(text: string): string | null {
  return text.trim() === "" ? null : text;
}
