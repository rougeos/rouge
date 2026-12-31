// A filename never contains NUL. Reserve it as an internal prefix only for
// ill-formed UTF-8, keeping every ordinary key identical to the filename.
import { isUtf8 } from "node:buffer";

// A typed name is one literal path component. Never interpret an internal
// byte key here, or let UTF-8 conversion replace an unmatched surrogate.
export function isTextName(name: string): boolean {
  return name.length > 0 && name !== "." && name !== ".."
    && !name.includes("/") && !name.includes("\0") && !/[\ud800-\udfff]/u.test(name);
}

// A stored key may also represent an exact, non-UTF-8 Linux filename.
export function isNameKey(value: unknown): value is string {
  return typeof value === "string" && (value.startsWith("\0") ? decodeBytes(value) !== undefined : isTextName(value));
}

function decodeBytes(key: string): Buffer | undefined {
  const bytes = Buffer.from(key.slice(1), "hex");
  if (!key.startsWith("\0") || bytes.toString("hex") !== key.slice(1)
    || bytes.includes(0) || bytes.includes(47) || isUtf8(bytes)) {
    return undefined;
  }
  return bytes;
}

export function nameBytes(key: string): Buffer {
  const bytes = decodeBytes(key);
  if (!bytes) {
    throw new TypeError("Invalid byte name");
  }
  return bytes;
}

// Keep readable spans (including actual U+FFFD). Escape only undecodable
// bytes, one at a time, even for truncated multi-byte sequences.
export function byteLabel(bytes: Buffer): string {
  let text = "";
  let start = 0;
  for (let i = 0; i < bytes.length;) {
    const first = bytes[i];
    const size = first < 128 ? 1 : first < 224 ? 2 : first < 240 ? 3 : 4;
    if (size === 1 || isUtf8(bytes.subarray(i, i + size))) {
      i += size;
    } else {
      text += bytes.toString("utf8", start, i) + "\\x" + first.toString(16).toUpperCase();
      start = ++i;
    }
  }
  return text + bytes.toString("utf8", start);
}

export function nameKey(bytes: Buffer) {
  return isUtf8(bytes) ? bytes.toString() : "\0" + bytes.toString("hex");
}

export function byteNames(items: readonly { name: Buffer }[]) {
  const counts = new Map<string, number>();
  const rows = items.map(({ name: bytes }) => {
    const name = nameKey(bytes);
    const label = name.startsWith("\0") ? byteLabel(bytes) : name;
    counts.set(label, (counts.get(label) ?? 0) + 1);
    return { name, label };
  });

  // A slash cannot occur in a real filename. Keep literal escape-looking
  // names intact, marking only colliding byte labels.
  const suffixes = new Set<string>();
  for (const row of rows) {
    if (row.name.startsWith("\0") && counts.get(row.label)! > 1) {
      const bytes = row.name.slice(1);
      let suffix = bytes.slice(-2);
      while (suffixes.has(row.label + "/" + suffix)) {
        suffix = bytes.slice(-suffix.length - 2);
      }
      suffixes.add(row.label + "/" + suffix);
      row.label += " ⟨/" + suffix.toUpperCase() + "⟩";
    }
  }
  return rows;
}

// Double literal backslashes before adding byte escapes,
// including those in a partially readable name. Preserve joiners in text.
export function destinationName(key: string): string {
  const text = key.startsWith("\0")
    ? byteLabel(Buffer.from([...nameBytes(key)].flatMap(byte => byte === 92 ? [92, 92] : [byte])))
    : key.replaceAll("\\", "\\\\");
  return text.replace(/[\p{Cc}\p{Bidi_Control}\p{Zl}\p{Zp}\u200b\ufeff]|^ | $/gu,
    char => "\\u{" + char.codePointAt(0)!.toString(16).toUpperCase() + "}");
}
