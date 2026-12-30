// T2740, the design round only: how an icon is drawn on a row selected in the accent. Nothing here lands.
import { drawnIcons, type DrawnIcon } from "./drawn-icons.ts";
import { fileSvg, fileSigns, type FileKind } from "./file-drawing.ts";
import { folderColors, toHex, toLch, type FolderColors } from "./folder-colors.ts";
import { folderSvg, picture, type FolderKind } from "./folder-drawing.ts";
import { contrast } from "./contrast.ts";

export type SelectedIcons = "today" | "own" | "deeper" | "ink" | "tile";

const FOLDERS = new Map<DrawnIcon, FolderKind | undefined>([
  [drawnIcons.folder, undefined], [drawnIcons.documents, "documents"], [drawnIcons.downloads, "downloads"], [drawnIcons.projects, "projects"],
]);
const FILES = new Map<DrawnIcon, FileKind | undefined>(
  (["file", "text", "pdf", "image", "video", "audio", "sheet", "slides", "code", "archive"] as const)
    .map(name => [drawnIcons[name], name === "file" ? undefined : name]),
);

/** The same color, `step` lighter or darker. */
function shift(hex: string, step: number): string {
  const [l, c, h] = toLch(hex);
  // A yellow that is only darkened goes brown: it turns toward orange (design/folder-icons.md).
  return toHex([Math.min(0.97, Math.max(0.12, l + step)), c, h > 40 && h < 110 ? h - 16 : h]);
}

function deeperColors(accent: string): FolderColors & { readonly smallSign: string } {
  const own = folderColors(accent);
  const deep = Object.fromEntries(Object.entries(own).map(([name, hex]) => [name, name === "paperFoot" ? hex : shift(hex as string, -0.21)])) as unknown as FolderColors;
  // The sign is pale: a deeper one is lost on the deeper front.
  const [, c, h] = toLch(accent);
  return { ...deep, smallSign: toHex([0.95, c * 0.3, h]) };
}

// One ink, on the tile's grid of 16 cells: the shape, with its sign and its fold cut out of it.
const FOLDER_SHAPE = "M0 3.4Q0 1 2.4 1H6Q7 1 7.600 2L8.600 3H13.600Q16 3 16 5.400V12.600Q16 15 13.600 15H2.400Q0 15 0 12.600Z";
const FILE_SHAPE = "M3.500 0H10L14 4V14.500Q14 16 12.500 16H3.500Q2 16 2 14.500V1.500Q2 0 3.500 0Z";
const FOLDER_SIGNS: Record<FolderKind, string> = {
  documents: "M4 7h8v1H4ZM4 9h8v1H4ZM4 11h5v1H4Z",
  downloads: "M7.500 6h1v4.200l1.800-1.800.700.700-3 3-3-3 .700-.700 1.800 1.800Z",
  projects: "M6 6.500l.700.700L4.900 9l1.800 1.800-.7.7L3.500 9ZM10 6.500l2.500 2.500-2.5 2.500-.7-.7L11.100 9 9.300 7.200Z",
};

function inkSvg(ink: string, shape: string, holes: string): string {
  return picture([
    `<mask id="cut" maskUnits="userSpaceOnUse" x="0" y="0" width="16" height="16"><rect width="16" height="16" fill="#fff"/><path d="${holes}" fill="#000"/></mask>`,
  ], [
    `<g transform="translate(96 96) scale(52)"><path d="${shape}" fill="${ink}" mask="url(#cut)"/></g>`,
  ]);
}

const made = new Map<string, DrawnIcon>();

/** The icon as `round` draws it on a row in the accent; the same object each time. */
export function onAccentIcon(icon: DrawnIcon, round: SelectedIcons): DrawnIcon {
  if (round === "today") return icon;
  const isFolder = FOLDERS.has(icon);
  const key = `${round}/${isFolder ? `d${FOLDERS.get(icon)}` : `f${FILES.get(icon)}`}`;
  let found = made.get(key);
  if (!found) {
    found = { svg: ({ accent, isSmall }) => {
      if (round === "ink") {
        const ink = contrast(accent, "#ffffff") >= 4.5 ? "#ffffff" : "#1a1a1a";
        const kind = FOLDERS.get(icon), file = FILES.get(icon);
        return isFolder
          ? inkSvg(ink, FOLDER_SHAPE, `M0 5h16v.800H0Z${kind ? FOLDER_SIGNS[kind] : ""}`)
          : inkSvg(ink, FILE_SHAPE, `M9.400 0h.800v3.800H14v.800H9.400Z${file ? fileSigns[file].small : ""}`);
      }
      if (isFolder) {
        return folderSvg({ kind: FOLDERS.get(icon), isSmall, isOnAccent: false, hasBar: false }, accent, round === "deeper" ? deeperColors(accent) : undefined);
      }
      // A tile keeps the sheet as it is at rest; elsewhere it has no ring, only a shade under it.
      const shade = round === "tile" ? undefined : round === "deeper" ? { color: shift(accent, -0.42), opacity: 0.55 } : { color: "#000000", opacity: 0.2 };
      return fileSvg({ kind: FILES.get(icon), isSmall, shade });
    } };
    made.set(key, found);
  }
  return found;
}
