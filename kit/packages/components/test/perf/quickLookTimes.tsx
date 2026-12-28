// How long Quick Look takes to show a photo, on a person's screen (T102;
// tests/bench/quick_look: keys.py presses the keys, table.py starts this and prints the table). A
// list with ROWS rows for each of the photos QL_PHOTOS (paths with a colon between), each row an
// item of its own, and the panel as Files uses it: a thumbnail held already, the file's picture
// from the system's picture helper (or the program QL_HELPER in its place, to try the script).
//
// One JSON line on standard output for each thing seen, `at` in milliseconds of the wall clock:
//   ready       the list is on screen and the thumbnails are made
//   key         the key reached the app's code; `n` counts the showings
//   thumbnail   the frame with the panel and the thumbnail was on screen
//   picture     the frame with the file's picture was on screen; `size` is what was decoded
//   failed      there is no picture, and why
import { writeSync } from "node:fs";
import { open } from "node:fs/promises";
import { useState, type FC } from "react";
import { CloseQuickLook, CommandScope, CommandWindow, defineShortcuts, NextPage, PreviousPage, ShowQuickLook, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { PICTURE_FORMATS, readPicture } from "@rouge-kit/pictures";
import { fake, Fakes, notifyOnNextCommit, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { readWith } from "../../../pictures/src/readPicture.ts";
import { List, QuickLook, type QuickLookItem } from "../../src/index.ts";
import { usePictureReadBy, useQuickLookPicture } from "../../src/useQuickLookPicture.ts";

//
// Constants.
//

const PHOTOS = (process.env.QL_PHOTOS ?? "").split(":");
const HELPER = process.env.QL_HELPER;
// keys.py opens the first and steps down over the others.
const ROWS = 21;
const KEYMAP = defineShortcuts([ShowQuickLook, CloseQuickLook, PreviousPage, NextPage], {
  "file.quickLook": STANDARD_SHORTCUTS["file.quickLook"],
  "file.closeQuickLook": STANDARD_SHORTCUTS["file.closeQuickLook"],
  "go.previousPage": STANDARD_SHORTCUTS["go.previousPage"],
  "go.nextPage": STANDARD_SHORTCUTS["go.nextPage"],
});

const tell = (seen: string, more: object = {}) => writeSync(1, `${JSON.stringify({ seen, at: Date.now(), ...more })}\n`);
const read: typeof readPicture = HELPER ? request => readWith({ command: [HELPER], isInFlatpak: false }, request) : readPicture;

async function smallOf(path: string) {
  const file = await open(path, "r");
  const small = await read({ file, size: { width: 128, height: 128 }, fit: "contain", formats: PICTURE_FORMATS, isBackground: true, signal: new AbortController().signal });
  await file.close();
  if (small.kind === "picture") return small.image;
  tell("failed", { why: `a thumbnail: ${small.kind}` });
  process.exit(1);
}

const ITEMS: QuickLookItem[] = [];
for (const path of PHOTOS) {
  const thumbnail = await smallOf(path);
  for (let row = 0; row < ROWS; row++) {
    const n = ITEMS.length;
    ITEMS.push({ id: `p${n}`, name: `Photo ${n}.jpg`, kind: "image/jpeg", thumbnail, open: () => open(path, "r") });
  }
}
const LIST = ITEMS.map(({ id, name }) => ({ id, title: name }));

let showings = 0;

/** The panel's own hook, with the frames it leads to told. */
function useTimedPicture(item: QuickLookItem) {
  // Made by the first render of a showing: the commit that follows draws it.
  const [n] = useState(() => {
    const count = ++showings;
    tell("key", { n: count });
    void notifyOnNextCommit().then(({ ms }) => tell("thumbnail", { n: count, at: ms }));
    return count;
  });
  return usePictureReadBy(item, async request => {
    const result = await read(request);
    if (result.kind === "picture") {
      const size = [result.image.width, result.image.height];
      // Nothing else in this window changes before the state it is given to.
      void notifyOnNextCommit().then(({ ms }) => tell("picture", { n, at: ms, size }));
    } else if (result.kind !== "canceled") {
      tell("failed", { n, why: result.kind });
    }
    return result;
  });
}

const FAKES = [fake(useQuickLookPicture, useTimedPicture)];

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-surface-1
`;

//
// Component.
//

const Photos: FC = () => {
  const [selected, setSelected] = useState("p0");
  const [isLooking, setIsLooking] = useState(false);
  const item = ITEMS.find(({ id }) => id === selected);
  useCommandHandler(ShowQuickLook, () => setIsLooking(!isLooking));

  return (
    <>
      <List label="Photos" items={LIST} selected={[selected]} shouldAutoFocus testID="photos" onSelectionChange={ids => setSelected(ids[0] ?? selected)} />
      {isLooking && item ? (
        <QuickLook item={item} testID="ql" onStep={() => {}} onOpen={() => {}} onClose={() => setIsLooking(false)} />
      ) : undefined}
    </>
  );
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP);

  return (
    <CommandWindow registry={registry}>
      <Page>
        <Fakes fakes={FAKES}>
          <CommandScope name="photos" className="grow">
            <Photos />
          </CommandScope>
        </Fakes>
      </Page>
    </CommandWindow>
  );
};

void notifyOnNextCommit().then(({ ms }) => tell("ready", { at: ms }));
render(<App />);
