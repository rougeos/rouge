import { useMemo, useState } from "react";
import { entry } from "@rouge-kit/canvas";
import { t } from "@rouge-kit/intl";
import { fake, Fakes } from "@rouge-kit/react";
import type { DialogState } from "./dialogRequest.ts";
import { FileDialog } from "./fileDialog.tsx";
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

function examples(isSaving: boolean, path = "Downloads") {
  return [PLACES, fake(useFileDialog, function usePreviewDialog() {
    const [draft, setDraft] = useState<DialogState>({
      path, selected: isSaving ? [] : ["Harbor plan.png"], name: isSaving ? "Coast at dusk.jpg" : undefined,
      direction: "ascending", filters: [], filter: undefined, isMatching: false,
    });
    const snapshot = draft.path ? DOWNLOADS : HOME;
    const state = useMemo(() => ({ ...draft, snapshot, visible: snapshot }), [draft, snapshot]);
    const update = (change: Partial<DialogState>) => setDraft({ ...draft, ...change });
    const navigation = useNavigation({ state, get: () => state, update });
    const { rows, byName } = folderRows(snapshot, state.direction, navigation.search);
    const isOpenable = (name: string) => byName.get(name)?.kind === "directory";
    const open = ([name]: readonly string[]) => navigation.go(draft.path ? `${draft.path}/${name}` : name);
    return {
      state, navigation, rows, allowsSeveral: false, acceptLabel: isSaving ? undefined : t.string`Attach`,
      hasDestinationHint: path === NESTED, check: undefined, mayConfirm: () => true,
      picture: () => undefined, onRowsInView: () => {}, cancel: () => {},
      changeName: name => update({ name, selected: [] }),
      changeOrder: direction => update({ direction }), changeFilter: () => {},
      links: {
        isOpenable, open, isDisabled: () => false, select: selected => update({ selected }), selectAll: () => {},
        focusName: () => { if (draft.selected.length) update({ selected: [] }); },
        reviewDestination: undefined, openChoice: !isSaving && draft.selected.length ? { kind: "eligible" } : undefined,
        async confirm(replace) {
          if (isOpenable(draft.selected[0])) open(draft.selected);
          else if (draft.name && byName.has(draft.name) && !replace) return "askReplace";
        },
      },
    };
  })];
}

const SAVE = examples(true);
const SUGGESTED = examples(true, NESTED);
const ATTACH = examples(false);

//
// Entries.
//

export const SimpleSave = entry("Simple Save", () => (
  <Fakes fakes={SAVE}>
    <FileDialog title={t`Save from Mail`} testID="file-dialog" />
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const SaveInDownloads = entry("Save in Downloads", () => (
  <Fakes fakes={SAVE}>
    <FileDialog title={t`Save from Mail`} isInitiallyBrowsing testID="file-dialog" />
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const SuggestedSave = entry("Save in a Suggested Folder", () => (
  <Fakes fakes={SUGGESTED}>
    <FileDialog title={t`Save from Mail`} testID="file-dialog" />
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });

export const Attach = entry("Attach a Picture", () => (
  <Fakes fakes={ATTACH}>
    <FileDialog title={t`Open in Mail`} testID="file-dialog" />
  </Fakes>
), { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" });
