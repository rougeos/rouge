// List and table: the components, their states, a 10,000-row table, and the choices put to the
// owner (the selection's look, where the focus ring goes).
import { inflateSync } from "node:zlib";
import { useEffect, useMemo, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { decodedImage, Fakes, type DecodedImage, type DecodedPixels } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { approvedIconFakes, approvedIconFile } from "../canvas/approvedIcons.ts";
import { appWindow, clock, file, fileImage, fileMusic, fileSpreadsheet, fileText, folder, image, music, video, type Icon as IconData } from "@rouge-kit/icons";
import { Table, type TableColumn, type TableSort } from "./table.tsx";
import type { ForcedState } from "./preview.tsx";
import { Button } from "./button.tsx";
import { List, type ListItem } from "./list.tsx";
import { Preview } from "./preview.tsx";
import { Switch } from "./switch.tsx";
import { WindowContent } from "./windowContent.tsx";
import { WindowFrame } from "./windowFrame.tsx";
import { Toolbar, ToolbarTitle } from "./toolbar.tsx";


//
// Types.
//

type File = { id: string; name: string; kind: string; size: number; modified: string; stamp: number; locked?: boolean };
type Item = { id: string; name: string; kind: string; size: string; icon: IconData; tone: "primary" | "secondary" | "accent" };
/** A pixel's red, green, blue and alpha (0 to 255) at `x`, `y`, each from 0 to 1 across the picture. */
type Paint = (x: number, y: number) => readonly [number, number, number, number];
type Pixels = { width: number; height: number; paint: Paint; isCut?: boolean };
type Sample = { id: string; name: string; kind: string; size: string; pixels?: Pixels };
/** An app; `share` is how much of an installation is done, 0 to 1. */
type AppRow = { id: string; name: string; status: "Installed" | "Installing" | "Uninstalled"; share?: number; pixels?: Pixels };

type MemoryRow = { id: string; name: string; memory: string; app?: { icon: AppIconFile | undefined }; isAbsent?: boolean; isDisabled?: boolean };

//
// Constants.
//

const NAMES = ["Annual Report", "Budget", "Brochure", "Contract", "Draft", "Floor Plan", "Invoice", "Letter", "Minutes", "Notes", "Photo", "Poster", "Proposal", "Recording", "Schedule", "Summary"];
const KINDS = ["Document", "Spreadsheet", "Image", "Audio", "Folder"];
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

function files(n: number): File[] {
  return Array.from({ length: n }, (_, i) => ({
    id: `f${i}`,
    name: `${NAMES[i % NAMES.length]} ${Math.floor(i / NAMES.length) + 1}`,
    kind: KINDS[(i * 7) % KINDS.length]!,
    size: ((i * 7919) % 98000) + 12,
    modified: `${MONTHS[(i * 5) % 12]} ${(i * 3) % 28 + 1}, 2026`,
    stamp: ((i * 5) % 12) * 100 + (i * 3) % 28 + 1,
  }));
}

const fmtSize = (kb: number) => (kb >= 1000 ? `${(kb / 1000).toFixed(1)} MB` : `${kb} KB`);
const COLUMNS: TableColumn<File>[] = [
  { id: "name", title: "Name", value: (f) => f.name, isSortable: true },
  { id: "modified", title: "Date Modified", value: (f) => f.modified, width: 130, isSortable: true },
  { id: "size", title: "Size", value: (f) => fmtSize(f.size), width: 84, isNumeric: true, isSortable: true },
  { id: "kind", title: "Kind", value: (f) => f.kind, width: 110, isSortable: true },
];

function sortFiles(rows: File[], sort: TableSort | null): File[] {
  if (!sort) return rows;
  const key = (f: File) => (sort.column === "size" ? f.size : sort.column === "modified" ? f.stamp : (f as any)[sort.column] as string);
  const out = [...rows].sort((a, b) => {
    const x = key(a), y = key(b);
    return x < y ? -1 : x > y ? 1 : 0;
  });
  return sort.direction === "ascending" ? out : out.reverse();
}

const SOME = files(14).map((f, i) => (i === 5 ? { ...f, name: "Locked Archive", locked: true } : f));


const LIST: ListItem[] = [
  { id: "inbox", title: "Annual Report", subtitle: "Edited Yesterday", icon: fileText, accessory: "2.4 MB" },
  { id: "photos", title: "Summer Photos", subtitle: "248 Items", icon: image, accessory: "1.1 GB" },
  { id: "music", title: "Recordings", subtitle: "12 Items", icon: music, accessory: "340 MB" },
  { id: "video", title: "Product Video", subtitle: "Shared With You", icon: video, accessory: "88 MB" },
  { id: "folder", title: "Archive", subtitle: "Locked", icon: folder, isDisabled: true },
  { id: "notes", title: "Meeting Notes With a Title Long Enough to Truncate", subtitle: "Edited Today", icon: fileText, accessory: "14 KB" },
];
const PLAIN: ListItem[] = LIST.map((i) => ({ ...i, subtitle: undefined }));
const PEOPLE: ListItem[] = [
  { id: "p1", title: "Maya Okafor", subtitle: "Looks good to me. Two small notes on the second page.", avatar: "MO", accessory: "4:39 PM" },
  { id: "p2", title: "Theo Lindqvist", subtitle: "The train is delayed again, so I'll be on the next one.", avatar: "TL", accessory: "4:28 PM", badge: 2, badgeLabel: "2 unread" },
  { id: "p3", title: "Priya Raman", subtitle: "Good luck today!", avatar: "PR", accessory: "Yesterday" },
  { id: "p4", title: "Lucia Ferreira", subtitle: "It's the one on the corner, across from the bakery.", avatar: "LF", accessory: "Monday", badge: 12, badgeLabel: "12 unread" },
  { id: "p5", title: "Jonah Becker", subtitle: "Talk soon.", avatar: "JB", accessory: "1/8/26" },
];


const STATES: [string, { forceState?: ForcedState[] }, boolean][] = [
  ["Not Focused", {}, false],
  ["Keyboard Focus", { forceState: ["focus"] }, false],
  ["Inactive Window", {}, true],
];


// Resizable columns (T191): the widths are this entry's state, shown under the table, so the app
// is seen to own them; the table keeps none.
const RESIZE_START = { name: 200, modified: 150, size: 84 };
type ResizeWidths = typeof RESIZE_START;
const resizableColumns = (w: ResizeWidths): TableColumn<File>[] => [
  { ...COLUMNS[0]!, width: w.name, isResizable: true },
  { ...COLUMNS[1]!, width: w.modified, isResizable: true },
  { ...COLUMNS[2]!, width: w.size, isResizable: true, maxWidth: 160 },
  COLUMNS[3]!,
];

// The focus ring and the selection's look (T164; this was the compare entry "where the focus ring
// goes", never put to the owner: the owner's rule answers it for the accent).
// Filled icons (T521) and icon tones by row (T523): folders and files whose glyphs have a filled
// twin, and three file kinds whose glyphs have none (the image, the audio and the spreadsheet),
// which keep their outlines; with tones, the folders in the accent and the application in the
// primary ink, the rest in the secondary (the default). The last is disabled.
const ITEMS: Item[] = [
  { id: "projects", name: "Projects", kind: "Folder", size: "--", icon: folder, tone: "accent" },
  { id: "receipts", name: "Receipts", kind: "Folder", size: "--", icon: folder, tone: "accent" },
  { id: "notes", name: "Meeting Notes", kind: "Document", size: "14 KB", icon: fileText, tone: "secondary" },
  { id: "figures", name: "Quarterly Figures", kind: "Spreadsheet", size: "88 KB", icon: fileSpreadsheet, tone: "secondary" },
  { id: "harbor", name: "Harbor at Dusk", kind: "PNG Image", size: "2.4 MB", icon: fileImage, tone: "secondary" },
  { id: "theme", name: "Opening Theme", kind: "MP3 Audio", size: "6.1 MB", icon: fileMusic, tone: "secondary" },
  { id: "sketch", name: "Sketchbook", kind: "Application", size: "48 MB", icon: appWindow, tone: "primary" },
  { id: "untitled", name: "Untitled", kind: "Plain Text", size: "1 KB", icon: file, tone: "secondary" },
  { id: "locked", name: "Locked Archive", kind: "Folder", size: "--", icon: folder, tone: "accent" },
];
const itemColumns = (isIconFilled: boolean, hasTones: boolean): TableColumn<Item>[] => [
  { id: "name", title: "Name", value: (f) => f.name, icon: (f) => f.icon, isIconFilled, iconTone: hasTones ? (f) => f.tone : undefined },
  { id: "kind", title: "Kind", value: (f) => f.kind, width: 100 },
  { id: "size", title: "Size", value: (f) => f.size, width: 70, isNumeric: true },
];
const ICON_ROWS = [
  { isIconFilled: true, hasTones: true, caption: "Filled, Tones by Row" },
  { isIconFilled: true, hasTones: false, caption: "Filled" },
  { isIconFilled: false, hasTones: false, caption: "Outline" },
] as const;
// The same in a list (T1141): each item says for itself whether its icon is filled and which tone it
// has.
const LIST_ICON_ROWS = [
  { icons: "tones", caption: "Tones by Row" },
  { icons: "folders", caption: "Folders Filled" },
  { icons: "default", caption: "Default" },
] as const;
const ICON_CASES = [
  { look: "fill", isFocused: true, caption: "Fill, Focused" },
  { look: "accent", isFocused: true, caption: "Accent, Focused" },
  { look: "tint", isFocused: true, caption: "Tint, Focused" },
  { look: "accent", isFocused: false, caption: "Accent, Not Focused" },
] as const;
const LIST_ICON_CASES = [
  ...ICON_CASES.map((c) => ({ ...c, key: `${c.look}${c.isFocused ? "" : "-rest"}`, isInactive: false })),
  { look: "accent", isFocused: true, caption: "Accent, Inactive Window", key: "accent-inactive", isInactive: true },
] as const;

// Pictures in rows (T642): each painted in code, at the sizes a decoder would hand over (32 pixels
// on the longer side), for the shapes a folder holds. One comes with a row of its pixels missing,
// so it is refused, and one has not arrived: both keep their icons.
const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const inDisc = (x: number, y: number, radius: number, blur: number) => Math.min(1, Math.max(0, (radius - Math.hypot(x, y)) / blur + 0.5));
// Apps' icons: five of our own (design/app-icons), drawn at 32 pixels and packed, since nothing decodes
// a file in an entry.
const appIcon = (packed: string): Pixels => {
  const rgba = inflateSync(Buffer.from(packed, "base64"));
  return { width: 32, height: 32, paint: (x, y) => {
    const at = (Math.floor(y * 32) * 32 + Math.floor(x * 32)) * 4;
    return [rgba[at]!, rgba[at + 1]!, rgba[at + 2]!, rgba[at + 3]!];
  } };
};
const APPS: readonly AppRow[] = [
  { id: "mail", name: "Mail", status: "Installed", pixels: appIcon("eNrtl2tMk1ccxt3HZWYflhkdLW0RJ6JOl7k50ahMQEGl1isiKGZX4zYEiiBDFHQGL0i8Tgyw2codpojI1anZsphli0RuBbUIIhSEMFssvZ3zPst5307x8hLAfdgHT/LLOf2f//M8Jz1N875jxrwa/8fRXhD5uqXqKx9b1Wex9srNx0hFWLq9YlOmvWLjM4Rk2ssYwQKl6zNJeVC6vSzomKMiOMZSHuLDvEaSbS7ZFECrNtWgKhS4shG4Egr8EvIMGwQuBwOX1wPVQUD1OqBqLVC5GqhcJXBpBWipqsZYqAoYTnZfYUgAV7bBgvL14C6sBXdhzSDWPl8rXg2ueBW44pXgzqvAnVOCOxcIrmgZuKIAcEX+QHEAuHNLLX1ZgUOe4Wri2rHWwjUNKFkDWrQStEglzD8zVj3hnBO+rhIoUoIWBoIWLAfNXwqa5w+a6wea4wua7QMU+sKa5dtwNdF7rOidZyj9wTLzAkHyloPwM0MJkq8EKWCsGISzns96loHkLgXJ8QfJXgyS5QuiXQSi8QbRLATVLACyvNF+0ttfLL8nPSABBYEgZ/0FtItBspeD5CpBclUgeYyVIPkCNJ+dVeXcDxR6swJAzi4B0fqBnPkEJN0LJGMeSPpc4Ox89JyclyB696f80pC9BI4ffeHI9AG5vBu0qRRUVwradEmE0iewPt1FJyX8TCp3wHFqNg8y56DvyOw00fzjCzX4aRHsaQvg0ChBb18Gvfs7aMuvI+C3JzDt7Wo4MnxgP/o+cGoW+g7N0ojmp87V4vR82I/Pgf2MCpy+Etydct6D3mJUDZNqXsPpy8HpK2BPXwJ7ynTg2Ez0Jc/QiuX3HpitxYmPYUv9ELZMFaihGbTjBjh9GbjmC8L3rRtE0+C59PGa9TIN0zIPe9pi2JKnAClT0ZvkKZ6/d6YWqR/Aun8GbKeXgXQ2gfa0gXbrQe9dB3frPLjGQtCG86D154X58bqY32M9rJfX9LTxHrYTi2Dd4w4kv4vene7i+YnTtDg0A9Z902D9wR+kUwf6oEXwenAXtOsWaOs1cLo8cPU5oHUFPFxdjlBrvSb0sF5e0wLS2QjrUW9YdyuA7yeiN04umt+zy1OLA+/BstcT1hOLQToaQLvvgHTdBuW5A9LdAtrZKPw26jUC+kpQQ6Ow1zWon2k7GmA9shCWBAWwZyJ6YobIj/fQInk6BpKmwHLMD+R+Pe9FDLeep0sP0lEH2lEnrF/Ycxvkfh0sqQswsFMOJLmhJ0Ymmt8d56HFvqkw75oMyxEfkPZaEEMzf4cvptmJyD7TttfCkjIfA9/JgN1u6I4eIn/HZC32esK8cxIGDnuD3KsV/DuaRgfT3qvFwMF5MMdKgV0KdKuHyI+ZpOWSPPAozg3mgwtA2m4KPvcbRwfTtt2Eef9cPNouAbdTAUOkVDTfEO2u5XZPRn+sAuZkL5DWGme+bnQwbWsNzPs+Qn+0BFy8HIaIIfKj3DQ0YRL6YxR4lOABeiMDtP1P0LY/RgfT3sjAo/hJ6FdLQePkMGxzFf3/bQ9XnKbx7jBtd4NJLcPAYS84ij+Fo+RzHlLyhcDFL1+Mc//ffqYdSJkDU6QEJrUr6A4Z2r+RnBbL12+VJZK4iTCqFTCp5TBGSGDc5iLMkVL+TKZoOUzbFcIZY5ywNauxPbWM7xW07/B6U6QrjFFSkFgZ9FtcEsXyr4e5KM3RChgjmYcrjBHSp+F9ZDBGyWFk51MrnMiFWpSIzok5SorroeOVYvmRXm++1fm1tNmqdsXDbVInEmEOlzz9WRQJHoY/UwuXwholRedWSTPLGOoZ8Mq6cetM26Q2S4QUD7+V4O+XhHkwL1O41Ma8h/MMXLX67eCuLS66/nAJbBHSl4J5MC/mOZJ3gKWKNyZcXDEu6K/Q8fvrwyZodJsnFDSETSgaDqyXaZiWeTCv/+CV6LUR8moMY/wDFtmQJQ==") },
  { id: "notes", name: "Notes", status: "Installed", pixels: appIcon("eNrtl01oHGUcxqM3EaUXYwtaD9KDelHEg9oIjRISgwipWgR7UepJQYRKUZRqPRgCUlNtkdYmK5Tm0kNp1MagRcnXJjFpmiY2MdltNutOdvZzdr7e3dnZR553Z/NlJsmihx76wo832fk/v2cy2Rl2a2pur1txDQwM3KXrer1lWR8IIb4SQpwWhcIZIcQWyJnTzDBLB13VdGua1ug4zjj+p1VwnHE6t9OtqqlG13Vt5kolwC2V/hN0cNGpquqm59DT03O3LfLXOV90S8u4PA9USWmtg4tudvj1RyKxhpKXc4pliiUgr8dhp+Zhp0OwUyGIdAhi9e7BY3Y6LGeZYXbZ45avBTt8r30y+RHP0ym6Eua1uV7Mfr0HM8cfwMzxB7fBbjnLDLPlcyj7uNjh159MZ0+W3y+uxAEQ7Xkfk8fuwNQX91QFM8w6q3xc7PDrT2W0Ds7kHRf5Qrk/fOldDB+pwegnd1ZF8EiNzNJBV97rT6W0Dv/rnwlwRhSKkoILRIPtmAw8h6lz9VXBDLN0VHzl658JbNVv54sS4QAidgH29DsQM4chZj/cHjOHy5nYBemo+LbuT8t+y5u3HcBa7IJ57RCSVw4g1PEkwp1PbQpnOMuMudglHXRZXn88mfbtj6tevyjCEg4sBzAXzsGaeBPRSw0Y/PReBI/t2BTOcJYZmeXfIByYwutXt+43bc47sAqAefN7GKOvQx97C5nht5EZPuTt/nCWGWalg/28EACUTfqVeDrAJ5VuFWDYBRh5wAh3wPzjANTLjZg58TBmv9mzKZzhLDPMSoddgG458rkYi/v3x5RkgDM5Mw+dCEAPnYE52oK/u/dhuLUWo207N2CXZKRtF4Zb75ezzDArHWZeOvkfYIdff1RRAw6feYaQ5CxAn/sWxtCL0IdfgzZ0ENrQG+s4KI8ZI/uhj7wCQ7IfxlCzzNJR8dHNDt/+mBrgbZrJ2ZKsWULur5Mwg41QLj6NydZaTLXtXMP11lrEu+tgjrwMY+glic59oEFm6aj4eAtEYv79kWg8wPs1rVlldBe5mXaYg/VQfngG4+27cfXEQ2vga/HLe2EMNUEfbFzG6N8ns3RUfHQvROO+/QsRpdMuAKmsiVTWQFIrQrvxJYy+Z2EMvgAz2LAhPKYPPL8GZpilgy466Q5HlE6//vmF2CkzX0IirZfRiogFP4N25QkY/XUw+vau7H3rfufeX9nrZIZZOio+uucXoqf8+m/Mhj42bBdqKidJZAVuXvsRE2cfx2THo5jseGx7nH1EZpilo+Kjmx1+/b/3B5uTGRPxpLZCykA0EkJkbgKR+WtYXGYSiyEP/uy9zhnOMsNsPLHioru/P9js1//e0aM7wgvKn3yvKmoGipqVLCVyWEoaHvqqfSO8uURuOU9XJidANzs2+wzY++tvLUoim09lLcTiGT6vvH09aZ/930hXIpunezufgX/6+ZdXwxFlaimhyfNOa8SujpyQWTroorOa7wBNTU33XezubRkMjn8+dnX6u7GJ6fNjE9Nd2+Q8M8zSQdftb3S35voHH0+JTg==") },
  { id: "terminal", name: "Terminal", status: "Installed" },
  { id: "videos", name: "Videos", status: "Installing", share: 0.42, pixels: appIcon("eNrtl9lTU1ccx+1jZ3zqTGf6P/jsQ6cd+uB01I5FRxDccKlaxXEvVtSwL0H2PQsEmoAgIWFJQkhYgqXjUkVAIVhZQoAQCJBASG5uEqTfzrkBEtDrQOtDHzwzn/mdOef7+37PvVnm3m3bPo3/45BmT3yuK6V3tfM9t1r57vw2nrdEW+QRbURTuEJ+IN6S5gJ3fkvB0q/NhfQuafbjz7eSrS6w79UJlns6+MAfJUCnEPhdAHQKfHWVh/wVeD46ioGOIkBX6KclF9DmLvfUZ9r3biZbkTOzV8dbpjt4gDZ/Cdo87zo0AXWNXC+ac7xQZ3uhzvKiKdOLpgwvVOmEJWizAE3mMl2bMvPBMxTFd2xX5zr15NyaHA9D80rV5K7Mc/3zVdTZHqizPFBnetCU4YEqww3VPTeUaR4ouB4oUt3QpAMNqU590cWO7Wz5VUmje1rz3qI5y82gDqjqLPpdMmk0ETJoqNJpKO/RUKbRUHJpKFNpKFJpNCb7UXHfooIzuoctvzZlKkaXBzSlu3xkkEpDm0ejnU9Dx3cxdR08H23FNFqLaLQWutBa4OttSCJQaEikUJ9AoZkLVHOmYljzk6b5bdmAKs3pg0tBk0OhT+3CQMsm0K7Q4sIrFYWme07UxxMcqItzQJ38N6rumPms+fFT4paMZShSHFCmOtCY7MBDgRP6Zgf61VtDr3GgvcgBGWcRdbGLkMcsQpXwFlXRZjHrbz7WLNFwl9CYaIciaRH6NgrWcRq2QCY2X61jNPq0FOQcO2R3FqCM86IyyiRhy6++a5I0p3hQHzsPTZYdNpML9mkaC1PvQtbZ9gI1xEPFXYD0lg0KjhuSXybY86PHJE2JNOR3bdBkzsM67sK82YX5yfWQa5saWILV6MbCe/bXMLtgHSP5NtREWdFwxwXJtTHW/PtRRokyjoIseg7qdBvmjCt5Jj/Ec1Lvgq7Yie46N0y9XuZ+k/VAHaOddDEeyhQrHtyYRf0tJ8SXjaz5kusGieKuE9KbM2jizmHWSDE+1gk/JGe0y4m6WCvq4mxoyV3EK6Ub5n4v812xBuhJL/FQJM6i6qoFdVGLKI80sOaLrwxLGqLteHBjGsrkGcwaKJ/XuB9yTYbnDshj5hhknDnIOXPQZtox/IjG/CTl10+4GI+GOAsqL01Bdn0BogtDrPnlkW8kdVE2VF02oTF+CjMjxIuCdczPvMmFkaeLkEZbUHvbgpqb00ztLLNiUu+ELVA/TjEe9RwzKi5MQHrFitJzf7Hmi34ekMiuzaIicgz1nEnMDDsxZ6TWYZugMPzIjvtXJ1F9w4y2wlkYnjmYc5HMudH1esuwE/LbJvx21ogHFy0Q/qRnzRee6ZPUXJqC+JwB8uhxWAadjB+5h6sQT1OfAzqeBQNtC7AafdcaqFnTjlKMR+3NMZSdHkHVeTN4J/pY8wWneiXVF0woPz0EadQopgedjM/MiHMdswbn2udC5hv3/TqK8ai5boAoYhCVZydQfKyXNb/4eJf4/tkxiE68RmXkMIzPXSv5/w7SSzwqzg+h5NgAKk4ZURDexfr/WxD+VFBx2oDS43qUHO2HJs2CHpnrP6HhTkN4uA/CI/0QR4wgL+SxgC0/62BHvDhiCMLDLyEIfwn+oV6UHO1D6bF+lB7vhyhCD9EJPcpODqDs1AZODjB7REO0pIf08kJ7wQ/zUX50EBnB7fFs+Zw90uCSsFfgh3aDF/oCvJAXKD4YQAhZI3vd4B8i9KzgWyMUb+jhhazSDUHoS3C+lwaz5e/eceaLnODON8KQXhQdeIai/SwcYGE/O8KDvcjZ1/mGZHzoGTAqSBRW+OOfHn7wCxTse/JRIF7EM+obUdhmnoGvfc0/krVb97rwhyfg7evawPP3rLFDPIgX8dzKO8COL3d+dWlnQTjn2+q0+CC5OOG7OmlCkFyWECSTfbjKZURLekgv8SBeH+GV6LMt8mlsYvwDlvgB6Q==") },
  { id: "player", name: "Player", status: "Installing", share: 0.07 },
  { id: "browser", name: "Browser", status: "Uninstalled", pixels: appIcon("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") },
  { id: "music", name: "Music", status: "Uninstalled", pixels: appIcon("eNrtl1tsFGUYhrk13nijicaYeCMBRASkEZXEgBiallJ7okY0GAxKU2o9BEkUUyMQ0ZhoPCBQoUugRYkiSC3lFC1tSUVaoXS7lHbLbtvd7uxhdnZ2Zv6Z2dnXfP9sl3IYSoMXXPAnTya7+3/v8+03h+xOmXJ33Ymrvb39HlmWF6qquo4x9jVjbAczjFrG2ATwPTuohmopg7Im45YkaYlpml34n5Zhml2UeStuQYgusSxLo7p0GrDS6duCMmhRpiAIN+2hubn5Xo3pF2h/ykrfHumrX9OibHI4+f3+wIvUL+03UzcmdS3cBViwSWUwzdTVdZY9C3I4zj4S+ZD6NFOWA7YrhXG+NGAkktC8w5Bbz0JsaERo8zaEv9s7zm/X0yKHkz8Si39vXy/WdfAMIwUWEaH09ENqbkVkx36M1nyDkYpPMPTK+/CVVMFXtBa+wgoE139p16auZNAih5M/Kkq7aI9uWtANix+zfgBiUwv83PM2Li+rsHmpknv9ZdUYKn+X4yuqRCDjH59FKxqVdjnPX3TRHkbf00hBJ0wbg3rf8zu8uavhK66Cv7QaQ6XV8JdUwVuwBu7FK3Fmfgna5xXCu3QNRtZ9YdcaVjbPnr/omsiv6SnOWB3vBUA44ydX+9wCHJ++GIenLcKhp/LQlL8SLe/U4Pzn2+AtqMDwe1sytVY2b2J/jPvVzH6OYUN+YfdBeBe9jr/LKtH60Ra49x7AyJnzkEJRMLo2qfdAFN78tzBUvTlbSzlqxh+KxBz9ISHjZymozISqm9leyB+q+w1988sR/e1k9l6j80LRzLTA0oDsHUH/ktXwr93EaznMhMIyfmFiv6LR/itQPwzA6M4D6MspQ/jnZt6PNn5OdL4sIDEwjP7Fq+Cr+BRKxs9zNJP7gzfxB0MxFz2pZNVAUhvDrlWptvYXXJxTDGFfE+9nbD58VswEPbQTvlFcWrgSl9+sQZKZNpoBWTX5zAIhZ38gGHHRnoSiQyZU3e5FNaBQ7fb98DxRiFD9H7wfRTNsyG8B8lAIwk9H0PfcCgy+8TGvlcmt6DyTzgA5nPzDQcFlpgEpyTgJhSGR1CHrFvePbN+P3hlLEdxzGEoavC+OkUKovhGXXlgFT85yjnfVBu4kxvIomxyO/oDgottUTGicuKxB0lOIdvdj+LNa9BdVwT1zGQK7D0FOIdtb9EwPd/bOK4Pn6XJ45paib8UHEGUN8aSWzaPr1B9w9vuHQy5mAjFJ5YiqAaG1C54Fr6JnRgHcc4rhnlmIkbqDSJhpSLLGj/6GRrgfXwZPTjn6csrRPWMp/nx5LURFh5hQs3mU7RsOOfp9/mCdZgDRuGKj6PBWbsKFafnomV0M9+wSdE/Nw8Uf6iEZFs+m+bgbT+DAQ/PQ8ujzOPrwM2iYugDu46cQVw1E48kMCih70B+sc/IP+AJbFT2NcExGWEwinFDRsbwKPVPz4JlVhO7p+Tj0yHy4j7aMy7Z7PV1bj19fq8SR9RvR33mBf3eeMw7KHvANb3Xye/q8G5KaBSGa4ESSDKe+2g7Xg0+i/oFZcD32LE59uxNRmV2TnURMNRBTTYiaiYikZjPGQ9nkcPK3tHXkRUQFoYh0hZgMd9s/OHuwGd7eAURkdvXnN2A0fOP3KbutrSPPyV9dU3PfoC/YS9dqUBARFOKckJiEIKkYjSay700OEWKCgbLJcbPfgMdO/lUUDMf1aFxFICTS8ypzvJaYw/F6eFY4rlP2rfwGbjp6onTQH+yhOVLfMYnQJkeC8VrKoCzKnMx/gNzc3PsPHj5WdLqja2Pnv+4fO8+5GzrPuffdIg1UQ7WUQVl3/9Hdmes/OFL7+w==") },
  { id: "radio", name: "Radio", status: "Uninstalled" },
];
const appColumns = (pictures: ReadonlyMap<string, DecodedImage>): readonly TableColumn<AppRow>[] => [
  { id: "name", title: "Name", value: (a) => a.name, icon: () => appWindow, iconTone: () => "primary", picture: (a) => pictures.get(a.id), isPictureIcon: true, flex: 2 },
  { id: "status", title: "Status", value: (a) => (a.share === undefined ? a.status : `${a.status}, ${Math.round(a.share * 100)}%`), width: 120 },
];
const ABSENT_CASES = [
  { id: "rest", caption: "At Rest", selected: [], isFocused: false },
  { id: "focused", caption: "Selected, with the Focus", selected: ["notes", "videos", "browser", "radio"], isFocused: true },
  { id: "unfocused", caption: "Selected, without the Focus", selected: ["notes", "videos", "browser", "radio"], isFocused: false },
] as const;
const SAMPLES: readonly Sample[] = [
  { id: "folder", name: "Selected Work", kind: "Folder", size: "--" },
  { id: "wide", name: "Harbor at Dusk", kind: "Wide, 3 to 2", size: "2.4 MB", pixels: { width: 32, height: 21, paint: (x, y) => {
    const sun = inDisc((x - 0.68) * 1.5, y - 0.52, 0.17, 0.05);
    const sky = y > 0.68 ? [28, 44, 84] : [mix(72, 246, y / 0.68), mix(60, 148, y / 0.68), mix(130, 96, y / 0.68)];
    const lit = y > 0.68 ? 0 : sun;
    return [mix(sky[0]!, 255, lit), mix(sky[1]!, 226, lit), mix(sky[2]!, 150, lit), 255];
  } } },
  { id: "tall", name: "Lighthouse", kind: "Tall, 1 to 2", size: "1.8 MB", pixels: { width: 16, height: 32, paint: (x, y) => {
    const isTower = y > 0.2 && Math.abs(x - 0.5) < 0.12 + y * 0.12;
    if (isTower) return Math.floor(y * 8) % 2 === 0 ? [214, 60, 52, 255] : [244, 240, 232, 255];
    return [mix(116, 196, y), mix(176, 222, y), 236, 255];
  } } },
  { id: "square", name: "Color Study", kind: "Square", size: "640 KB", pixels: { width: 32, height: 32, paint: (x, y) => [mix(230, 40, x), mix(70, 190, y), mix(120, 220, (x + y) / 2), 255] } },
  { id: "strip", name: "Panorama", kind: "Strip, 8 to 1", size: "9.1 MB", pixels: { width: 32, height: 4, paint: (x) => [mix(40, 240, x), mix(120, 180, x), mix(90, 60, x), 255] } },
  { id: "tiny", name: "Checker", kind: "Tiny, 4 by 4", size: "1 KB", pixels: { width: 4, height: 4, paint: (x, y) => ((Math.floor(x * 4) + Math.floor(y * 4)) % 2 === 0 ? [30, 30, 34, 255] : [250, 204, 60, 255]) } },
  { id: "light", name: "White Page", kind: "Nearly white", size: "88 KB", pixels: { width: 25, height: 32, paint: (x, y) => (y > 0.12 && y < 0.88 && Math.floor(y * 32) % 4 === 0 && x > 0.14 && x < 0.86 ? [176, 176, 180, 255] : [252, 252, 252, 255]) } },
  { id: "dark", name: "Night Sky", kind: "Nearly black", size: "1.2 MB", pixels: { width: 32, height: 24, paint: (x, y) => ((Math.floor(x * 32) * 7 + Math.floor(y * 24) * 13) % 61 === 0 ? [220, 224, 240, 255] : [12, 14, 24, 255]) } },
  { id: "clear", name: "Badge", kind: "Transparent", size: "12 KB", pixels: { width: 32, height: 32, paint: (x, y) => [48, 160, 110, 255 * (inDisc(x - 0.5, y - 0.5, 0.46, 0.05) - inDisc(x - 0.5, y - 0.5, 0.2, 0.05))] } },
  { id: "broken", name: "Damaged Scan", kind: "Refused", size: "310 KB", pixels: { width: 32, height: 32, isCut: true, paint: () => [255, 0, 0, 255] } },
  { id: "waiting", name: "Not Here Yet", kind: "None so far", size: "3.3 MB" },
];
const sampleColumns = (pictures: ReadonlyMap<string, DecodedImage>): TableColumn<Sample>[] => [
  { id: "name", title: "Name", value: (f) => f.name, icon: (f) => (f.id === "folder" ? folder : fileImage), picture: (f) => pictures.get(f.id) },
  { id: "kind", title: "Kind", value: (f) => f.kind, width: 110 },
  { id: "size", title: "Size", value: (f) => f.size, width: 70, isNumeric: true },
];
const EMPTY_COLUMNS = sampleColumns(new Map());
// A list as Messages draws its conversations, beside the table.
const CONVERSATIONS: readonly ListItem[] = [
  { id: "ada", title: "Ada Moreau", subtitle: "The boat leaves at nine, do not be late", avatar: "AM", accessory: "9:41" },
  { id: "climbing", title: "Climbing Group", subtitle: "Saturday works for me", avatar: "CG", accessory: "9:12" },
  { id: "noor", title: "Noor Haddad", subtitle: "I sent you the plans", avatar: "NH", accessory: "Yesterday" },
  { id: "jonas", title: "Jonas Lind", subtitle: "Thank you!", avatar: "JL", accessory: "Monday" },
];
const FOCUS_CASES = [
  { focused: "list", caption: "The List Has the Focus" },
  { focused: "table", caption: "The Table Has the Focus" },
  { focused: undefined, caption: "To Try: Click in One, Then in the Other, or Press Tab" },
] as const;
// As Files draws its rows: filled icons, the folders in the accent.
const filesColumns = (pictures: ReadonlyMap<string, DecodedImage>): TableColumn<Sample>[] => {
  const [name, ...others] = sampleColumns(pictures);
  return [{ ...name!, isIconFilled: true, iconTone: (f) => (f.id === "folder" ? "accent" : "secondary") }, ...others];
};
const PICTURE_SIZES = [
  { size: "small", caption: "Small: Rows of 20 pt" },
  { size: "regular", caption: "Regular: 24 pt" },
  { size: "large", caption: "Large: 28 pt" },
] as const;

const RING_CASES = [
  { look: "fill", sel: true, caption: "Gray: the Ring on the Keyboard's Row" },
  { look: "accent", sel: true, caption: "Accent: No Ring, the Accent Shows the Focus" },
  { look: "accent", sel: false, caption: "Accent, Nothing Selected: the Ring Around the List" },
] as const;


//
// Props.
//

interface FilesTableProps {
  readonly count?: number;
  readonly data?: File[];
  readonly initialSort?: TableSort | null;
  readonly isFramed?: boolean;
  readonly defaultSelected?: string[];
  readonly size?: "small" | "regular" | "large";
  readonly look?: "fill" | "accent" | "tint";
  readonly forceState?: ForcedState[];
  readonly reveal?: string;
  readonly testID?: string;
}

interface IconTableProps {
  readonly isIconFilled: boolean;
  readonly hasTones: boolean;
  readonly look: "fill" | "accent" | "tint";
  readonly isFocused: boolean;
  readonly testID: string;
}

interface IconListProps {
  /** Which icons are filled and have their tone: all (`tones`), the folders', or none. */
  readonly icons: "tones" | "folders" | "default";
  readonly look: "fill" | "accent" | "tint";
  readonly isFocused: boolean;
  readonly testID: string;
}

interface EmptyTableProps {
  readonly message: string;
  readonly action?: string;
  readonly testID: string;
}

interface FocusPairProps {
  readonly focused: "list" | "table" | undefined;
  readonly testID: string;
}

interface AppsTableProps {
  readonly rows: readonly AppRow[];
  readonly selected: readonly string[];
  readonly isFocused: boolean;
  readonly testID: string;
}

interface PictureTableProps {
  readonly size?: "small" | "regular" | "large";
  readonly look?: "fill" | "accent" | "tint";
  readonly testID: string;
}

//
// Style.
//

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Pane = tiwi.view`
  flex
  flex-col
  bg-surface-1
  rounded-lg
  corner-continuous
  border-hairline
  border-line-1
  overflow-hidden
`;

const Readout = tiwi.text`
  text-xs
  text-secondary
  tabular-nums
`;

const Row6 = tiwi.view`
  flex
  flex-row
  gap-6
`;

const Row4 = tiwi.view`
  flex
  flex-row
  gap-4
`;

const Stack4 = tiwi.view`
  flex
  flex-col
  gap-4
`;

const Stack3 = tiwi.view`
  flex
  flex-col
  gap-3
`;

const Labeled = tiwi.view`
  flex
  flex-col
  gap-2
`;

const TableBox = tiwi.view`
  flex
  flex-col
  w-[560px]
  h-[380px]
`;

const TableNotes = tiwi.view`
  flex
  flex-col
  gap-2
  w-[300px]
`;

const ShortPane = tiwi(Pane)`
  w-[300px]
  h-[200px]
`;

const TallPane = tiwi(Pane)`
  w-[300px]
  h-[280px]
`;

const RingPane = tiwi(Pane)`
  w-[300px]
  h-[160px]
`;

const ListNotes = tiwi.view`
  flex
  flex-col
  gap-2
  w-[240px]
`;

const StateBox = tiwi.view`
  flex
  flex-col
  w-[480px]
  h-[220px]
`;

const ShortBox = tiwi.view`
  flex
  flex-col
  w-[480px]
  h-[160px]
`;

const LookBox = tiwi.view`
  flex
  flex-col
  w-[480px]
  h-[240px]
`;

const LongBox = tiwi.view`
  flex
  flex-col
  w-[620px]
  h-[420px]
`;

const ResizeBox = tiwi.view`
  flex
  flex-col
  w-[680px]
  h-[360px]
`;

const ResizeNote = tiwi(Note)`
  w-[680px]
`;

const LooksNote = tiwi(Note)`
  w-[820px]
`;

const Looks = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-4
`;

const RingNote = tiwi(Note)`
  w-[800px]
`;

const Edges = tiwi.view`
  flex
  flex-row
  gap-12
`;

const CardSplit = tiwi.view`
  flex
  flex-row
  w-full
  h-full
`;

const CardSide = tiwi.view`
  w-[100px]
  shrink-0
`;

const FramedSide = tiwi.view`
  flex
  flex-col
  gap-2
  w-[560px]
`;

const PageCard = tiwi.view`
  flex
  flex-col
  gap-3
  p-5
  bg-surface-1
  rounded-lg
  corner-continuous
`;

const PageText = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const FramedBox = tiwi.view`
  flex
  flex-col
  h-[200px]
`;

// As tall as its rows with their inset (the header 28, 8 rows of 24, the inset 8 at each end, the
// frame's hairline), so that the inset shows below the last row as above the first.
const IconBox = tiwi.view`
  flex
  flex-col
  w-[340px]
  h-[261px]
`;

const IconListBox = tiwi(IconBox)`
  w-[270px]
  h-[222px]
`;

const IconNote = tiwi(Note)`
  w-[1408px]
`;

const AppsBox = tiwi.view`
  flex
  flex-col
  w-[340px]
  h-[310px]
  bg-surface-1
`;

// As tall as the samples' rows at the large size, with their inset.
const PictureBox = tiwi.view`
  flex
  flex-col
  w-[380px]
  h-[354px]
`;

const EmptyMessage = tiwi.view`
  flex
  flex-col
  items-center
  gap-3
`;

const EmptyWords = tiwi.text`
  text-secondary
`;

const FocusNote = tiwi(Note)`
  w-[736px]
`;

const ConversationsPane = tiwi.view`
  flex
  flex-col
  w-[280px]
  h-[228px]
  border-hairline
  border-line-1
  rounded-lg
  corner-continuous
  overflow-hidden
`;

const FilesPane = tiwi.view`
  flex
  flex-col
  w-[440px]
  h-[228px]
`;

/** Keeps a switch beside its words, not at the far end of the entry. */
const SwitchBox = tiwi.view`
  flex
  flex-col
  w-[280px]
`;

const PictureNote = tiwi(Note)`
  w-[1172px]
`;

//
// Component.
//

/** A table that sorts its rows when a header asks. */
const FilesTable: FC<FilesTableProps> = props => {
  const { count, data, initialSort, isFramed, defaultSelected, size, look, forceState, reveal, testID } = props;
  const base = useMemo(() => data ?? files(count ?? 40), [data, count]);
  const [sort, setSort] = useState<TableSort | null>(initialSort === undefined ? { column: "name", direction: "ascending" } : initialSort);
  const rows = useMemo(() => sortFiles(base, sort), [base, sort]);
  return (
    <Table label="Files" rows={rows} rowKey={(f) => f.id} columns={COLUMNS} isDisabled={(f) => !!f.locked}
      sort={sort ?? undefined} onSort={setSort} isFramed={isFramed} defaultSelected={defaultSelected} size={size} look={look} forceState={forceState} reveal={reveal} testID={testID} />
  );
};


const ResizableTable: FC = () => {
  const [widths, setWidths] = useState<ResizeWidths>(RESIZE_START);
  const [sort, setSort] = useState<TableSort | null>({ column: "name", direction: "ascending" });
  const data = useMemo(() => files(10000), []);
  const rows = useMemo(() => sortFiles(data, sort), [data, sort]);
  return (
    <Stack3>
      <ResizeBox>
        <Table label="Files" rows={rows} rowKey={(f) => f.id} columns={resizableColumns(widths)} sort={sort ?? undefined} onSort={setSort} isFramed
          onColumnResize={(column, width) => setWidths((w) => ({ ...w, [column]: width }))} testID="table-resize" />
      </ResizeBox>
      <Readout testID="table-resize-widths">{`Name ${widths.name} pt, Date Modified ${widths.modified} pt, Size ${widths.size} pt (at most 160), Kind takes the rest`}</Readout>
      <ResizeNote>Drag the separator at a column's end (a 7 pt zone around it, the column-resize cursor over it and through the drag): the column follows the pointer, the columns after it move, the ones before keep their widths. The widths above are this entry's state: the table reports every change and draws what it is given, so it keeps nothing. A column stops at its title and sort mark, Size at 160, and Name where Kind would go below its own minimum: the table does not scroll sideways. 10,000 rows: the rows follow the header in the same frame without being rendered again.</ResizeNote>
    </Stack3>
  );
};

/** A small files table, its first column's icons filled or outlined, toned by row or not. */
const IconTable: FC<IconTableProps> = props => {
  const { isIconFilled, hasTones, look, isFocused, testID } = props;
  const columns = useMemo(() => itemColumns(isIconFilled, hasTones), [isIconFilled, hasTones]);
  return (
    <Table label="Files" rows={ITEMS} rowKey={(f) => f.id} columns={columns} isDisabled={(f) => f.id === "locked"} defaultSelected={["receipts", "notes"]} look={look}
      isFramed forceState={isFocused ? ["focus"] : undefined} testID={testID} />
  );
};

const IconList: FC<IconListProps> = props => {
  const { icons, look, isFocused, testID } = props;
  const items = useMemo(() => ITEMS.map((f): ListItem => {
    const isSet = icons === "tones" || (icons === "folders" && f.kind === "Folder");
    return { id: f.id, title: f.name, icon: f.icon, isDisabled: f.id === "locked", ...(isSet && { isIconFilled: true, iconTone: f.tone }) };
  }), [icons]);
  return (
    <List label="Files" items={items} selectionMode="multiple" defaultSelected={["receipts", "notes"]} look={look}
      forceState={isFocused ? ["focus"] : undefined} testID={testID} />
  );
};

/** The rows' pictures, by row: what an app keeps of those its decoder has handed over. */
function usePictures(rows: readonly { readonly id: string; readonly pixels?: Pixels }[]): ReadonlyMap<string, DecodedImage> {
  return useMemo(() => {
    const pictures = new Map<string, DecodedImage>();
    for (const { id, pixels } of rows) {
      if (!pixels) continue;
      const { width, height, paint, isCut } = pixels;
      const rgba = new Uint8Array(width * (isCut ? height - 1 : height) * 4);
      for (let i = 0; i < rgba.length / 4; i++) rgba.set(paint(((i % width) + 0.5) / width, (Math.floor(i / width) + 0.5) / height).map(Math.round), i * 4);
      const made = decodedImage({ width, height, rgba });
      if (made.kind === "decoded") pictures.set(id, made.image);
    }
    return pictures;
  }, [rows]);
}

/** A table with no rows that says why, and what can be done. */
const EmptyTable: FC<EmptyTableProps> = props => {
  const { message, action, testID } = props;
  return (
    <Table label="Files" rows={[] as Sample[]} rowKey={(f) => f.id} columns={EMPTY_COLUMNS} isFramed testID={testID}
      emptyContent={action ? <EmptyMessage><EmptyWords>{message}</EmptyWords><Button testID={`${testID}-action`}>{action}</Button></EmptyMessage> : undefined}
      emptyText={message} />
  );
};

/** Messages' list and Files' table side by side, in the look they have by themselves. */
const FocusPair: FC<FocusPairProps> = props => {
  const { focused, testID } = props;
  const pictures = usePictures(SAMPLES);
  const columns = useMemo(() => filesColumns(pictures), [pictures]);
  return (
    <Row4>
      <ConversationsPane>
        <List label="Conversations" items={CONVERSATIONS} accessoryPlacement="title" selectionMode="single" defaultSelected={["climbing"]}
          forceState={focused === "list" ? ["focus"] : undefined} testID={`${testID}-list`} />
      </ConversationsPane>
      <FilesPane>
        <Table label="Files" rows={SAMPLES.slice(0, 7)} rowKey={(f) => f.id} columns={columns} defaultSelected={["wide", "tall"]}
          isFramed forceState={focused === "table" ? ["focus"] : undefined} testID={`${testID}-table`} />
      </FilesPane>
    </Row4>
  );
};

/** An apps folder: installed apps, and those that are not there now, whose rows are absent: two being
 *  installed, and three that were removed and whose data was kept. */
const AppsTable: FC<AppsTableProps> = props => {
  const { rows, selected, isFocused, testID } = props;
  const pictures = usePictures(APPS);
  const columns = useMemo(() => appColumns(pictures), [pictures]);
  return (
    <Table label="Apps" rows={rows} rowKey={(a) => a.id} columns={columns} defaultSelected={selected}
      isAbsent={(a) => a.status !== "Installed"}
      isFramed forceState={isFocused ? ["focus"] : undefined} testID={testID} />
  );
};

/** The same apps at rest, selected with the focus and without it. The switch lets the two installations
 *  go on, a step a second, until each app is there; off, they stand still, as the pictures need. */
const AbsentCases: FC = () => {
  const [isRunning, setIsRunning] = useState(false);
  const [step, setStep] = useState(0);
  const rows = useMemo(() => APPS.map((a): AppRow => {
    if (a.share === undefined) return a;
    const share = a.share + step * 0.03;
    return share < 0.995 ? { ...a, share } : { ...a, status: "Installed", share: undefined };
  }), [step]);

  useEffect(() => {
    if (!isRunning) return;
    const timer = setInterval(() => setStep((s) => (s + 1) % 40), 1000);
    return () => clearInterval(timer);
  }, [isRunning]);

  return (
    <>
      <SwitchBox><Switch isChecked={isRunning} onChange={setIsRunning} testID="tab-running">Let the Installations Go On</Switch></SwitchBox>
      <Row4>
        {ABSENT_CASES.map((c) => (
          <Labeled key={c.id}>
            <Caption>{c.caption}</Caption>
            <PictureBox><AppsTable rows={rows} selected={c.selected} isFocused={c.isFocused} testID={`tab-${c.id}`} /></PictureBox>
          </Labeled>
        ))}
      </Row4>
    </>
  );
};

/** The samples in a table, those with a picture showing it in their icon's place. */
const PictureTable: FC<PictureTableProps> = props => {
  const { size, look, testID } = props;
  const pictures = usePictures(SAMPLES);
  const columns = useMemo(() => sampleColumns(pictures), [pictures]);
  return (
    <Table label="Files" rows={SAMPLES} rowKey={(f) => f.id} columns={columns} defaultSelected={["tall", "square"]} size={size} look={look}
      isFramed forceState={look ? ["focus"] : undefined} testID={testID} />
  );
};

//
// Entries.
//

export const Tables = entry("Table", () => (
  <Row6>
    <TableBox><FilesTable isFramed data={SOME} defaultSelected={["f2", "f1", "f8"]} testID="table" /></TableBox>
    <TableNotes>
      <Note>Click selects a row; Shift-click selects from the anchor, Command-click (Control elsewhere) toggles a row; Up and Down move, with Shift they extend from the anchor, with Option they go to the ends; Command-A selects all; typing selects by name. Home, End and the Page keys scroll and leave the selection, as AppKit's. A click on a header sorts by it, again to reverse; the app sorts, the table shows the chevron. Locked Archive is disabled. Numbers align to the end with digits of equal width.</Note>
      <Note>Measured on macOS (NSTableView, inset style, and Finder's list view): rows 24 pt; the header 28 pt with 11 pt titles in line with the cells' text; a 1 pt separator 16 pt tall at each column's end; the selection inset 10 pt from the sides, adjacent selected rows merged into one shape; no lines between rows. Ours: rows 20, 24 or 28 pt by control size; header titles 12 pt in secondary ink; the selection fill-3 (fill-2 in an inactive window) with the 8 pt continuous corner; the chevron a 16 pt Lucide chevron at stroke 2.</Note>
    </TableNotes>
  </Row6>
), { group: "Components/List and Table", size: [920, 420] });

export const Lists = entry("List", () => (
  <Row6>
    <Labeled>
      <Caption>One Line</Caption>
      <ShortPane><List label="Files" items={PLAIN} defaultSelected={["photos"]} testID="list-plain" /></ShortPane>
    </Labeled>
    <Labeled>
      <Caption>With Subtitles, Multiple Selection</Caption>
      <TallPane><List label="Files" items={LIST} selectionMode="multiple" defaultSelected={["photos", "music"]} testID="list-two" /></TallPane>
    </Labeled>
    <Labeled>
      <Caption>People, Accessory on the Title Line</Caption>
      <TallPane><List label="Conversations" items={PEOPLE} defaultSelected={["p2"]} accessoryPlacement="title" look="accent" testID="list-people" /></TallPane>
    </Labeled>
    <ListNotes>
      <Note>A list box: an icon, a title, an optional subtitle and an accessory at the end in secondary ink with digits of equal width. The same selection and keys as the table. Ours: 24 pt rows (40 with subtitles, a 13 pt title over a 12 pt subtitle); the icon 16 pt in a 22 pt column, as the sidebar's. A person's row (ours): initials in a 32 pt disc, 52 pt rows, the accessory on the title's line, and a count in an accent capsule (16 pt, 11 pt semibold figures) at the end of the subtitle's line, announced with the name ("Theo Lindqvist, 2 unread").</Note>
    </ListNotes>
  </Row6>
), { group: "Components/List and Table", size: [1230, 340] });

export const TableStates = entry("Table: states", () => (
  <Preview>
    <Stack4>
      <Row4>
        {STATES.map(([name, p, inactive]) => (
          <Labeled key={name}>
            <Caption>{name}</Caption>
            <view inactive={inactive}>
              <StateBox><FilesTable isFramed data={SOME} defaultSelected={["f2", "f1", "f8"]} forceState={p.forceState} testID={`ts-${name}`} /></StateBox>
            </view>
          </Labeled>
        ))}
      </Row4>
      <Row4>
        <Labeled>
          <Caption>Empty</Caption>
          <ShortBox><FilesTable isFramed data={[]} testID="ts-empty" /></ShortBox>
        </Labeled>
        <Labeled>
          <Caption>Unsorted, Small</Caption>
          <ShortBox><FilesTable isFramed data={SOME} initialSort={null} size="small" defaultSelected={["f1"]} testID="ts-small" /></ShortBox>
        </Labeled>
        <Labeled>
          <Caption>Sorted by Size, Descending, Large</Caption>
          <ShortBox><FilesTable isFramed data={SOME} initialSort={{ column: "size", direction: "descending" }} size="large" testID="ts-large" /></ShortBox>
        </Labeled>
      </Row4>
    </Stack4>
  </Preview>
), { group: "Components/List and Table", size: [1520, 500] });

export const TableLong = entry("Table: 10,000 rows", () => (
  <LongBox><FilesTable isFramed count={10000} defaultSelected={["f3"]} testID="table-long" /></LongBox>
), { group: "Components/List and Table", size: [660, 460] });

export const TableResizable = entry("Table: resizable columns", () => <ResizableTable />, { group: "Components/List and Table", size: [720, 580] });

export const TableLooks = entry("Table: selection look (compare)", () => (
  <Preview>
    <Stack3>
      <LooksNote>Fill: fill-3 with primary ink whether the table has the focus or not. Accent (the default since 2026-12-23, and macOS's): the accent while the table has the focus, under the ink of higher contrast on it (accent-ink: near-black on this yellow, where white would be 1.9:1), fill-3 when it does not. Tint (T127): a soft tint of the accent under the usual ink, focused or not. Shown with the table focused by the keyboard, then accent unfocused.</LooksNote>
      <Looks style={{ w: 1480 }}>
        {(["fill", "accent", "tint"] as const).map((look) => (
          <Labeled key={look}>
            <Caption>{{ fill: "Fill, Focused", accent: "Accent, Focused", tint: "Tint, Focused" }[look]}</Caption>
            <LookBox><FilesTable isFramed data={SOME} look={look} forceState={["focus"]} defaultSelected={["f2", "f1", "f8"]} testID={`tl-${look}`} /></LookBox>
          </Labeled>
        ))}
        <Labeled>
          <Caption>Accent, Not Focused</Caption>
          <LookBox><FilesTable isFramed data={SOME} look="accent" defaultSelected={["f2", "f1", "f8"]} testID="tl-accent-rest" /></LookBox>
        </Labeled>
      </Looks>
    </Stack3>
  </Preview>
), { group: "Components/List and Table", size: [1520, 720] });

export const FocusRingPlacements = entry("Lists: the focus ring and the selection", () => (
  <Preview>
    <Stack3>
      <RingNote>The owner, 2026-12-18: "For item lists that have a very clear keyboard focus state already (the item selection becomes accent when focused) we don't need the list to have an outline on keyboard focus." Shown focused from the keyboard. Gray (and Tint) look the same with and without the focus, so the ring stays on the keyboard's row: it is the only sign. Accent turns the selection to the accent while the list has the focus, so no ring is drawn on it (a cursor moved off the selection still gets one). With nothing selected no row shows the focus, so the list keeps a ring around itself: today the renderer's default one (3 pt, the system's blue), not our focus ring (an open question for the owner). To try: Tab into a list in the Messages prototype, or into the Files table (both Accent).</RingNote>
      {RING_CASES.map((c) => (
        <Row4 key={`${c.look}-${c.sel}`}>
          <Labeled>
            <Caption>{`${c.caption}: Table`}</Caption>
            <ShortBox><FilesTable isFramed data={SOME} look={c.look} forceState={["focus"]} defaultSelected={c.sel ? ["f1", "f2"] : []} testID={`fr-t-${c.look}${c.sel ? "" : "-none"}`} /></ShortBox>
          </Labeled>
          <Labeled>
            <Caption>{`${c.caption}: List`}</Caption>
            <RingPane><List label="Files" items={PLAIN} look={c.look} className="py-1" forceState={["focus"]} defaultSelected={c.sel ? ["photos"] : []} testID={`fr-l-${c.look}${c.sel ? "" : "-none"}`} /></RingPane>
          </Labeled>
        </Row4>
      ))}
    </Stack3>
  </Preview>
), { group: "Components/List and Table", size: [860, 760] });

// A table's edges (T126): filling its area, the header from the area's top edge to edge, the
// area's rounded clip its corners (a window's content card); and framed, set in a page with its
// own edge. A press on a corner header fills the corner (kit-canvas state "#te-card-h-name" press).
export const TableEdges = entry("Table: edges", () => (
  <Edges>
    <Labeled>
      <Caption>Filling its area: a window's content card</Caption>
      <WindowFrame title="Documents" width={720} height={300} layout="unified" toolbar={<Toolbar label="Documents"><ToolbarTitle title="Documents" /></Toolbar>}>
        <CardSplit>
          <CardSide />
          <WindowContent><FilesTable data={SOME} defaultSelected={["f2"]} testID="te-card" /></WindowContent>
        </CardSplit>
      </WindowFrame>
    </Labeled>
    <FramedSide>
      <Caption>Framed: set in a page</Caption>
      <PageCard>
        <PageText>A table among other content keeps its own edge (framed): the surface in a hairline, its 10 pt corners clipping the header's press.</PageText>
        <FramedBox><FilesTable data={SOME} isFramed defaultSelected={["f1"]} testID="te-framed" /></FramedBox>
      </PageCard>
      <Note>No outer margin: the header runs edge to edge, its first and last cells holding the 10 pt that keep the titles in line with the cells' text, so a press on a corner header fills the corner up to the area's rounded edge. The rows keep the selection's 10 pt inset (AppKit's inset table, measured).</Note>
    </FramedSide>
  </Edges>
), { group: "Components/List and Table", size: "content", padding: 24, background: "sunken" });

export const TableFilledIcons = entry("Table: filled icons", () => (
  <Preview>
    <Stack3>
      <IconNote>A column with isIconFilled draws its icons as their filled twins, in the outline's place, size and ink; a glyph with no filled twin keeps its outline (the spreadsheet, the image and the audio file here). iconTone gives a row's icon its ink at rest: the accent (the folders), primary (the application) or secondary (the default). Selected, on the accent the icon takes the selection's ink and on the tint the primary ink, as the text does; on a gray fill (the fill look, the accent without the focus) it keeps its own tone, so a selected folder stays in the accent. A disabled row's icon is dimmed with its text, whatever its tone. The rows' text is primary; the rows have an 8 pt inset above the first and below the last. Focused from the keyboard, then the accent unfocused.</IconNote>
      {ICON_ROWS.map((row) => (
        <Row4 key={row.caption}>
          {ICON_CASES.map((c) => (
            <Labeled key={c.caption}>
              <Caption>{`${row.caption}: ${c.caption}`}</Caption>
              <IconBox><IconTable isIconFilled={row.isIconFilled} hasTones={row.hasTones} look={c.look} isFocused={c.isFocused} testID={`tfi-${row.isIconFilled ? "filled" : "outline"}${row.hasTones ? "-tones" : ""}-${c.look}${c.isFocused ? "" : "-rest"}`} /></IconBox>
            </Labeled>
          ))}
        </Row4>
      ))}
    </Stack3>
  </Preview>
), { group: "Components/List and Table", size: "content", padding: 24 });

export const ListFilledIcons = entry("List: filled icons", () => (
  <Preview>
    <Stack3>
      <IconNote>An item with isIconFilled draws its icon as its filled twin, in the outline's place, size and ink; a glyph with no filled twin keeps its outline. iconTone gives the icon its ink at rest: the accent (the folders), secondary (the files) or primary (the application). An item with neither keeps the outline in its title's ink (Default). Selected, on the accent and on the tint the icon takes the title's ink; on a gray fill it keeps its own tone, as a table's does. A disabled row's icon is dimmed with its title, whatever its tone. Focused from the keyboard, then the accent unfocused and in an inactive window.</IconNote>
      {LIST_ICON_ROWS.map((row) => (
        <Row4 key={row.icons}>
          {LIST_ICON_CASES.map((c) => (
            <Labeled key={c.key}>
              <Caption>{`${row.caption}: ${c.caption}`}</Caption>
              <view inactive={c.isInactive}>
                <IconListBox><IconList icons={row.icons} look={c.look} isFocused={c.isFocused} testID={`lfi-${row.icons}-${c.key}`} /></IconListBox>
              </view>
            </Labeled>
          ))}
        </Row4>
      ))}
    </Stack3>
  </Preview>
), { group: "Components/List and Table", size: "content", padding: 24 });

// The rows' inset (T523): at the start of a long table and at its end, where the last row is
// shown with the inset below it, as the keyboard's move to it and End leave it.
export const TableInset = entry("Table: the rows' inset", () => (
  <Row4>
    <Labeled>
      <Caption>At Its Start</Caption>
      <ShortBox><FilesTable isFramed count={40} initialSort={null} defaultSelected={["f0"]} testID="tin-start" /></ShortBox>
    </Labeled>
    <Labeled>
      <Caption>At Its End</Caption>
      <ShortBox><FilesTable isFramed count={40} initialSort={null} defaultSelected={["f39"]} reveal="f39" testID="tin-end" /></ShortBox>
    </Labeled>
  </Row4>
), { group: "Components/List and Table", size: "content", padding: 24 });

export const TablePictures = entry("Table: pictures in rows", () => (
  <Stack3>
    <PictureNote>A column with picture shows a row's picture in its icon's place, for the rows that have one. It is fitted whole in the icon's 16 pt box at its own shape, with a small corner and a hairline that follow that shape, and centered where the icon was: no row is taller and no text moves. It takes no ink and keeps its colors on a selection. The folder has none; the damaged scan's pixels were refused; the last has not arrived: each keeps its icon. Every picture here is painted in code.</PictureNote>
    <Row4>
      {PICTURE_SIZES.map((c) => (
        <Labeled key={c.size}>
          <Caption>{c.caption}</Caption>
          <PictureBox><PictureTable size={c.size} testID={`tpi-${c.size}`} /></PictureBox>
        </Labeled>
      ))}
    </Row4>
  </Stack3>
), { group: "Components/List and Table", size: "content", padding: 24 });

const flatSquare: DecodedPixels = { width: 32, height: 32, rgba: new Uint8Array(32 * 32 * 4).map((_, i) => [40, 120, 90, 255][i % 4]!) };
const disc: DecodedPixels = { width: 32, height: 32, rgba: new Uint8Array(32 * 32 * 4).map((_, i) => [190, 80, 50, Math.hypot((Math.floor(i / 4) % 32) - 15.5, Math.floor(i / 128) - 15.5) < 14 ? 255 : 0][i % 4]!) };
const APP_ROWS: readonly MemoryRow[] = [
  { id: "files", name: "Files", memory: "182 MB", app: { icon: approvedIconFile("Files") } },
  { id: "terminal", name: "Terminal", memory: "96 MB", app: { icon: approvedIconFile("Terminal") } },
  { id: "square", name: "Full Square", memory: "310 MB", app: { icon: { folder: "made", file: "square", stamp: "1" } } },
  { id: "disc", name: "Round", memory: "54 MB", app: { icon: { folder: "made", file: "disc", stamp: "1" } } },
  { id: "bare", name: "An App With No Icon", memory: "12 MB", app: { icon: undefined } },
  { id: "launch", name: "Opening Text Editor\u2026", memory: "" },
  { id: "removed", name: "Removed, Selected", memory: "", app: { icon: approvedIconFile("Mail") }, isAbsent: true },
  { id: "removedSquare", name: "Removed Square", memory: "", app: { icon: { folder: "made", file: "square", stamp: "1" } }, isAbsent: true },
  { id: "removedBare", name: "Removed, No Icon", memory: "", app: { icon: undefined }, isAbsent: true },
  { id: "disabled", name: "Disabled", memory: "", app: { icon: approvedIconFile("Music") }, isDisabled: true },
];
const APP_COLUMNS: TableColumn<MemoryRow>[] = [
  { id: "name", title: "Name", value: (r) => r.name, app: (r) => r.app, icon: () => clock },
  { id: "memory", title: "Memory", value: (r) => r.memory, width: 90, isNumeric: true },
];

export const TableApps = entry("Table: apps' icons", () => (
  <Fakes fakes={approvedIconFakes({ square: flatSquare, disc })}>
    <Row4>
      {(["light", "dark"] as const).map((appearance) => (
        <AppsBox key={appearance} appearance={appearance}>
          <Table className="grow" testID={`tap-${appearance}`} label="Apps" rows={APP_ROWS} rowKey={(r) => r.id} columns={APP_COLUMNS} defaultSelected={["terminal", "removed"]} isAbsent={(r) => !!r.isAbsent} isDisabled={(r) => !!r.isDisabled} forceState={["focus"]} />
        </AppsBox>
      ))}
    </Row4>
  </Fakes>
), { group: "Components/List and Table", size: "content", padding: 24 });

export const TableAbsentRows = entry("Table: rows whose item is not there now", () => (
  <Preview>
    <Stack3>
      <PictureNote>Two states: an app that is there, and one that is not there now, whose row is paler. Videos and Player are being installed; Browser, Music and Radio were removed and their data kept. A paler row is selected and reached with the keyboard as any other, so that an app being installed can be moved to the Trash. It stays paler when it is selected, with the focus and without it; the Status column says why. How far an installation is stands there in words, and the switch lets both go on. An app that is done takes the full contrast of one that is there. The apps' icons are drawn as they are (isPictureIcon), without the corner and the line of a photo.</PictureNote>
      <AbsentCases />
    </Stack3>
  </Preview>
), { group: "Components/List and Table", size: "content", padding: 24 });

export const ListsSelection = entry("Lists: the selection follows the focus", () => (
  <Preview>
    <Stack3>
      <FocusNote>Every list and table by itself, with no look named: the selection is in the accent in the one that has the focus, and gray in the others, so that the accent says where the keyboard is, as the focus ring does on other controls. A sidebar keeps its gray.</FocusNote>
      {FOCUS_CASES.map((c) => (
        <Labeled key={c.caption}>
          <Caption>{c.caption}</Caption>
          <FocusPair focused={c.focused} testID={`lsf-${c.focused ?? "live"}`} />
        </Labeled>
      ))}
    </Stack3>
  </Preview>
), { group: "Components/List and Table", size: "content", padding: 24 });

export const TableEmptyContent = entry("Table: no rows, with something to do", () => (
  <Row4>
    <Labeled><Caption>A Text Alone</Caption><PictureBox><EmptyTable message="This folder is empty" testID="tec-text" /></PictureBox></Labeled>
    <Labeled><Caption>A Folder That Could Not Be Read</Caption><PictureBox><EmptyTable message="This folder could not be read" action="Try Again" testID="tec-fault" /></PictureBox></Labeled>
    <Labeled><Caption>A Search With No Matches</Caption><PictureBox><EmptyTable message="No matches" action="Clear Search" testID="tec-search" /></PictureBox></Labeled>
  </Row4>
), { group: "Components/List and Table", size: "content", padding: 24 });
