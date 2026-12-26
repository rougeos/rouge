import { isAbsolute } from "node:path";
import { isNameKey, nameBytes } from "./byteNames.ts";

// Only the selected file's key is a name. Its label can also be another
// file's literal name. Every component of its parent may itself be bytes.
export function filePath(home: string, folder: string, key: string): Buffer {
  if (!isAbsolute(home) || home.includes("\0") || /[\ud800-\udfff]/u.test(home)) {
    throw new TypeError("Invalid Files home");
  }
  const bytes: Buffer[] = [Buffer.from(home.replace(/\/+$/, ""))];
  for (const part of [...(folder ? folder.split("/") : []), key]) {
    if (!isNameKey(part)) {
      throw new TypeError("Invalid Files entry");
    }
    if (part.startsWith("\0")) {
      bytes.push(Buffer.from("/"), nameBytes(part));
    } else {
      bytes.push(Buffer.from("/" + part));
    }
  }
  return Buffer.concat(bytes);
}
