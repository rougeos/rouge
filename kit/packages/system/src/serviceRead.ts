// What the readers of the services' answers share: each takes a value as it came from the JSON and
// gives it typed, or throws, and then the answer is not one (serviceCall.ts).

export type Fields = Record<string, unknown>;

export function fieldsOf(v: unknown): Fields {
  if (typeof v !== "object" || v === null || Array.isArray(v)) throw new Error("not an object");
  return v as Fields;
}

export function listOf<T>(v: unknown, read: (item: unknown) => T): T[] {
  if (!Array.isArray(v)) throw new Error("not a list");
  return v.map(read);
}

export function textOf(v: unknown): string {
  if (typeof v !== "string") throw new Error("not a text");
  return v;
}

/** A whole number, 0 or more: a size, a time, a percentage. */
export function countOf(v: unknown): number {
  if (!Number.isSafeInteger(v) || (v as number) < 0) throw new Error("not a whole number");
  return v as number;
}

export function truthOf(v: unknown): boolean {
  if (typeof v !== "boolean") throw new Error("not a yes or no");
  return v;
}

/** `v` if it is one of `known`. */
export function oneOf<T extends string>(v: unknown, known: readonly T[]): T | "not-known" {
  return known.find((k) => k === v) ?? "not-known";
}
