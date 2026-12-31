import { useMemo, useState } from "react";
import { entry } from "@rouge-kit/canvas";
import type { FileAccess } from "@rouge-kit/apps";
import { Preview, useQuickLookPicture } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { fake, Fakes } from "@rouge-kit/react";
import type { DialogState } from "./dialogRequest.ts";
import { FileDialog } from "./fileDialog.tsx";
import { previewMime } from "./fileKinds.ts";
import { folderRows } from "./folderRows.ts";
import { useFileDialog } from "./useFileDialog.ts";
import { useNavigation } from "./useNavigation.ts";
import { useStandardFolders } from "./useStandardFolders.ts";

//
// Constants.
//

const NESTED = "Projects/Coast survey/December/Downloads";
const HOME = { entries: ["Documents", "Downloads", "Projects"].map(name => ({ name, kind: "directory" as const })) };
const DOWNLOADS = { entries: [
  { name: "Field notes", kind: "directory" as const },
  ...["Coast at dusk.jpg", "City guide.pdf", "Cliff walk.gpx", "Ferry times.pdf", "Harbor plan.png", "Packing list.txt",
    "Route notes.md", "Tide chart.pdf", "Trail photos.zip"].map(name => ({ name, kind: "file" as const })),
] };
const PLACES = fake(useStandardFolders, () => ({
  destinations: [
    { kind: "documents", path: "Documents", displayPath: "Documents" },
    { kind: "downloads", path: "Downloads", displayPath: "Downloads" },
    { kind: "projects", path: "Projects", displayPath: "Projects" },
  ],
  isPending: false,
  hints: undefined,
}));

const NO_PICTURE = fake(useQuickLookPicture, () => ({ picture: undefined, failure: "unsupported" }));

const PICTURES = [
  { name: "JPEG", kinds: [], patterns: ["*.jpg"] },
  { name: "PNG", kinds: [], patterns: ["*.png"] },
];

function examples(isSaving: boolean, path = "Downloads", filters: DialogState["filters"] = [], access?: FileAccess) {
  return [PLACES, NO_PICTURE, fake(useFileDialog, function usePreviewDialog(preview) {
    const [draft, setDraft] = useState<DialogState>({
      path, selected: isSaving ? [] : access === "save" ? ["Coast at dusk.jpg", "Harbor plan.png"] : ["Harbor plan.png"],
      name: isSaving ? "Coast at dusk.jpg" : undefined, access,
      direction: "ascending", filters, filter: filters.length ? 0 : undefined, isMatching: false,
    });
    const snapshot = draft.path ? DOWNLOADS : HOME;
    const state = useMemo(() => {
      const suffix = draft.filter === undefined ? undefined : filters[draft.filter].patterns[0].slice(1);
      const visible = suffix
        ? { entries: snapshot.entries.filter(row => row.kind === "directory" || row.name.endsWith(suffix)) }
        : snapshot;
      return { ...draft, snapshot, visible };
    }, [draft, snapshot]);
    const update = (change: Partial<DialogState>) => setDraft({ ...draft, ...change });
    const navigation = useNavigation({ state, get: () => state, update });
    const { rows, byName } = folderRows(state.visible, state.direction, navigation.search);
    const selected = preview?.name ?? draft.selected[0];
    const item = preview?.snapshot === snapshot && byName.get(selected)?.kind === "file" ? {
      id: selected, name: selected, kind: previewMime(selected) ?? "application/octet-stream", thumbnail: undefined,
      open: async () => { throw new Error("Sample files have no contents"); },
    } : undefined;
    const isOpenable = (name: string) => byName.get(name)?.kind === "directory";
    const open = ([name]: readonly string[]) => navigation.go(draft.path ? `${draft.path}/${name}` : name);
    return {
      state, navigation, rows, item, allowsSeveral: !!access, acceptLabel: isSaving || access ? undefined : t.string`Attach`,
      readOnlyFiles: access && draft.path === "Downloads" ? new Set(["Coast at dusk.jpg"]) : undefined,
      hasDestinationHint: path === NESTED, check: undefined, mayConfirm: () => true,
      picture: () => undefined, onRowsInView: () => {}, cancel: () => {},
      changeAccess: access => update({ access }),
      changeName: name => update({ name, selected: [] }),
      changeOrder: direction => update({ direction }), changeFilter: filter => update({ filter, selected: [] }),
      links: {
        isOpenable, open, isDisabled: () => false, select: selected => update({ selected }), selectAll: () => {},
        focusName: () => { if (draft.selected.length) update({ selected: [] }); },
        reviewDestination: undefined, openChoice: !isSaving && draft.selected.length ? { kind: "eligible" } : undefined,
        async confirm(replace) {
          if (isOpenable(draft.selected[0])) open(draft.selected);
          else if (draft.name && snapshot.entries.some(item => item.name === draft.name) && !replace) return "askReplace";
        },
      },
    };
  })];
}

const SAVE = examples(true);
const SAVE_WITH_TYPE = examples(true, "Downloads", PICTURES);
const SUGGESTED = examples(true, NESTED);
const ATTACH = examples(false);
const OPEN = examples(false, "Downloads", [], "save");
const OPEN_FOR_READING = examples(false, "Downloads", [], "read");

//
// Entries.
//

export const SimpleSave = entry("Simple Save", () => (
  <Fakes fakes={SAVE}>
    <Preview><FileDialog title={t`Save from Mail`} testID="file-dialog" /></Preview>
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const SaveInDownloads = entry("Save in Downloads", () => (
  <Fakes fakes={SAVE}>
    <Preview><FileDialog title={t`Save from Mail`} isInitiallyBrowsing testID="file-dialog" /></Preview>
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const SimpleSaveWithFileType = entry("Simple Save with File Type", () => (
  <Fakes fakes={SAVE_WITH_TYPE}>
    <Preview><FileDialog title={t`Save from Mail`} testID="file-dialog" /></Preview>
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const SaveWithFileType = entry("Save with File Type", () => (
  <Fakes fakes={SAVE_WITH_TYPE}>
    <Preview><FileDialog title={t`Save from Mail`} isInitiallyBrowsing testID="file-dialog" /></Preview>
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const SuggestedSave = entry("Save in a Suggested Folder", () => (
  <Fakes fakes={SUGGESTED}>
    <Preview><FileDialog title={t`Save from Mail`} testID="file-dialog" /></Preview>
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const Attach = entry("Attach a Picture", () => (
  <Fakes fakes={ATTACH}>
    <Preview><FileDialog title={t`Open in Mail`} testID="file-dialog" /></Preview>
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const OpenMixed = entry("Open a Mixed Selection", () => (
  <Fakes fakes={OPEN}>
    <Preview><FileDialog title={t`Open in Editor`} testID="file-dialog" /></Preview>
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const OpenForReading = entry("Open with Reading Only", () => (
  <Fakes fakes={OPEN_FOR_READING}>
    <Preview><FileDialog title={t`Open in Editor`} testID="file-dialog" /></Preview>
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });
