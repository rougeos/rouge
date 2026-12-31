// Quick Look over a list of PDFs (test/quick_look_pages.py, T102, T2816): two of twelve pages drawn
// in code (the fourth lies down, the seventh is damaged) and one that needs a password. The machine
// has no picture helper: the panel's own reader of pages reads them through the sample's, so that the
// opens and the reading near what is in view are the real ones. The list has the keyboard, the app
// keeps whether the thumbnails show, and the readouts say the row selected and that choice.
import { writeFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { join } from "node:path";
import { useState, type FC } from "react";
import { CloseQuickLook, CommandScope, CommandWindow, defineShortcuts, NextPage, PreviousPage, ShowQuickLook, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { fake, Fakes, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { List, QuickLook, type QuickLookItem } from "../../src/index.ts";
import { readLockedSample, readSamplePage } from "../../src/quickLookSamplePages.ts";
import { usePagesReadBy, useQuickLookPages } from "../../src/useQuickLookPages.ts";

//
// Constants.
//

const DIR = process.env.QL_DIR ?? "";
const LOCKED = "Contract.pdf";

const ITEMS: readonly QuickLookItem[] = ["Garden plan.pdf", "Travel notes.pdf", LOCKED].map((name, i) => {
  const path = join(DIR, `${i}.pdf`);
  writeFileSync(path, "drawn in code");
  return { id: `f${i}`, name, kind: "application/pdf", thumbnail: undefined, open: () => open(path, "r") };
});
const ROWS = ITEMS.map(({ id, name }) => ({ id, title: name }));
const KEYMAP = defineShortcuts([ShowQuickLook, CloseQuickLook, PreviousPage, NextPage], {
  "file.quickLook": STANDARD_SHORTCUTS["file.quickLook"],
  "file.closeQuickLook": STANDARD_SHORTCUTS["file.closeQuickLook"],
  "go.previousPage": STANDARD_SHORTCUTS["go.previousPage"],
  "go.nextPage": STANDARD_SHORTCUTS["go.nextPage"],
});
const FAKES = [fake(useQuickLookPages, (item, inView, thumbnailsInView) => usePagesReadBy(item, inView, thumbnailsInView, item.name === LOCKED ? readLockedSample : readSamplePage))];

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly v: unknown;
}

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

const Pane = tiwi.view`
  flex
  flex-col
  flex-1
  min-h-0
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, v } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${String(v)}`}>{`${id}=${String(v)}`}</Readout>;
};

const Files: FC = () => {
  const [selected, setSelected] = useState("f0");
  const [isLooking, setIsLooking] = useState(false);
  const [areThumbnailsShown, setAreThumbnailsShown] = useState(false);
  useCommandHandler(ShowQuickLook, () => setIsLooking(!isLooking));

  return (
    <>
      <Pane>
        <List label="Files" items={ROWS} selected={[selected]} shouldAutoFocus testID="files" onSelectionChange={ids => setSelected(ids[0] ?? selected)} />
      </Pane>
      <Out id="out-selected" v={selected} />
      <Out id="out-kept" v={areThumbnailsShown} />
      {isLooking ? (
        <QuickLook
          item={ITEMS.find(({ id }) => id === selected)!}
          areThumbnailsShown={areThumbnailsShown}
          testID="ql"
          onStep={() => {}}
          onThumbnailsChange={setAreThumbnailsShown}
          onClose={() => setIsLooking(false)}
        />
      ) : undefined}
    </>
  );
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP);

  return (
    <CommandWindow registry={registry}>
      <Page testID="page">
        <Fakes fakes={FAKES}>
          <CommandScope name="files" className="grow">
            <Files />
          </CommandScope>
        </Fakes>
      </Page>
    </CommandWindow>
  );
};

render(<App />);
