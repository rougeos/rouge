import type { ContentSize } from "@rouge-kit/react";

// D542, T643. The 600 × 840 proof opens as wide as the 520 pt page in Peek.
// Both orientations get the same long edge. Kit adds the window chrome.
const PAGE_LIMIT = 728;

export function pdfContentSize(page: ContentSize, room?: ContentSize): ContentSize {
  const width = room ? Math.min(PAGE_LIMIT, Math.max(1, room.width)) : PAGE_LIMIT;
  const height = room ? Math.min(PAGE_LIMIT, Math.max(1, room.height)) : PAGE_LIMIT;
  const scale = Math.min(1, width / page.width, height / page.height);
  return {
    width: Math.max(1, Math.round(page.width * scale)),
    height: Math.max(1, Math.round(page.height * scale)),
    isProportional: true,
  };
}
