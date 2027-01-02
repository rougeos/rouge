import { nameBytes } from "./byteNames.ts";

// Kinds to request from the picture helper. An extension only schedules work.
// The helper checks the actual file against this list before decoding.
export const THUMBNAIL_KINDS = ["jpeg", "png", "avif", "svg"] as const;

export function suffix(name: string) {
  // A byte name's display label may end in a collision marker. Check the
  // actual key, preserving every ASCII byte of the extension.
  const leaf = name.startsWith("\0") ? nameBytes(name).toString("latin1") : name;
  const dot = leaf.lastIndexOf(".");
  return dot === -1 ? "" : leaf.slice(dot + 1).toLowerCase();
}

// Extensions that are two spellings of one kind.
const SPELLINGS: Readonly<Record<string, string>> = { jpg: "jpeg", htm: "html", tif: "tiff", yml: "yaml" };

/** By their names, which is all a menu can know at once. What reads the files has the last word. */
export function isOneKind(names: readonly string[]): boolean {
  return new Set(names.map(name => SPELLINGS[suffix(name)] ?? suffix(name))).size === 1;
}

function supportedKind(extension: string) {
  const kind = extension === "jpg" ? "jpeg" : extension;
  return THUMBNAIL_KINDS.find(value => value === kind);
}

export function thumbnailKind(name: string) {
  return supportedKind(suffix(name));
}

// WebP and GIF still get their ordinary image icon. PDF changes
// also invalidate the preview row without scheduling a thumbnail.
export function previewMime(name: string): string | undefined {
  const extension = suffix(name);
  if (extension === "pdf") return "application/pdf";
  if (extension === "webp" || extension === "gif") return `image/${extension}`;
  const kind = supportedKind(extension);
  return kind && (kind === "svg" ? "image/svg+xml" : `image/${kind}`);
}

export function isImageName(name: string): boolean {
  return previewMime(name)?.startsWith("image/") ?? false;
}

export function isPreviewName(name: string): boolean {
  return previewMime(name) !== undefined;
}
