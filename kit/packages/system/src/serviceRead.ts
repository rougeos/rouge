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

/** A list of the folders of `files`. A level that is not known makes the whole list `not-known`: it
 *  may be more than any that is known, and leaving its folder out would say less. */
export function foldersOf<T>(v: unknown, read: (name: string, level: "read" | "write", item: Fields) => T): readonly T[] | "not-known" {
  const folders = listOf(v, (item) => {
    const o = fieldsOf(item);
    const level = oneOf(textOf(o.level), ["read", "write"]);
    return level === "not-known" ? level : read(textOf(o.name), level, o);
  });
  return folders.includes("not-known") ? "not-known" : (folders as T[]);
}
