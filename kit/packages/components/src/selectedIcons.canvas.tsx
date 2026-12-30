// T2740, the design round only: what an icon looks like on a selected row of a table.
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { decodedImage, Fakes, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { createConnection } from "node:net";
import { approvedIconFakes, approvedIconFile } from "../canvas/approvedIcons.ts";
import { Column } from "./column.tsx";
import { drawnIcons, type DrawnIcon } from "./drawn-icons.ts";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { SelectionLookContext } from "./selection-look.ts";
import type { SelectedIcons } from "./selected-icons-round.ts";
import { Table, type TableColumn } from "./table.tsx";

//
// Types.
//

interface Item {
  readonly name: string;
  readonly icon: DrawnIcon;
  readonly picture?: DecodedImage;
  readonly app?: { readonly icon: AppIconFile | undefined };
}

//
// Constants.
//

const OPTIONS: readonly { id: SelectedIcons; title: string }[] = [
  { id: "today", title: "Today" },
  { id: "own", title: "A · Own colors" },
  { id: "deeper", title: "B · Darker folder" },
  { id: "ink", title: "C · Flat, one color" },
  { id: "tile", title: "D · Plate behind" },
];

const ACCENTS = [
  { value: "#f0b100", label: "Yellow" },
  { value: "#00c950", label: "Green" },
  { value: "#00bba7", label: "Teal" },
  { value: "#2b7fff", label: "Blue" },
  { value: "#8e51ff", label: "Purple" },
  { value: "#fb2c36", label: "Red" },
];

const STATES = [
  { title: "Light, window in front", appearance: "light", isBehind: false },
  { title: "Dark, window in front", appearance: "dark", isBehind: false },
  { title: "Light, window behind", appearance: "light", isBehind: true },
  { title: "Dark, window behind", appearance: "dark", isBehind: true },
] as const;

/** A small landscape standing in for a photograph's thumbnail. */
function photo(): DecodedImage | undefined {
  const width = 64, height = 48;
  const rgba = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const ridge = 24 + 7 * Math.sin(x / 9) + 3 * Math.sin(x / 3.5);
      const sun = Math.hypot(x - 47, y - 12) < 6;
      const color = y > 36 ? [40, 96, 128] : y > ridge ? [52, 74, 58] : sun ? [255, 236, 180] : [120 + y * 4, 170 + y * 2, 225];
      rgba.set([...color, 255], (y * width + x) * 4);
    }
  }
  const made = decodedImage({ width, height, rgba });
  return made.kind === "decoded" ? made.image : undefined;
}

const PHOTO = photo();

const ROWS: readonly Item[] = [
  { name: "Harbor", icon: drawnIcons.folder },
  { name: "Documents", icon: drawnIcons.documents },
  { name: "Projects", icon: drawnIcons.projects },
  { name: "Coast.jpg", icon: drawnIcons.image, picture: PHOTO },
  { name: "Data.bin", icon: drawnIcons.file },
  { name: "Notes.txt", icon: drawnIcons.text },
  { name: "Report.pdf", icon: drawnIcons.pdf },
  { name: "Backup.zip", icon: drawnIcons.archive },
  { name: "Clip.mp4", icon: drawnIcons.video },
  { name: "Mail", icon: drawnIcons.file, app: { icon: approvedIconFile("Mail") } },
];
/** One folder alone, then a run of several, and the app alone. */
const SELECTED = ["Harbor", "Projects", "Coast.jpg", "Data.bin", "Notes.txt", "Report.pdf", "Mail"];

const COLUMNS: readonly TableColumn<Item>[] = [
  { id: "name", title: "Name", value: item => item.name, icon: item => item.icon, picture: item => item.picture, app: item => item.app },
];

const FOCUSED = { focus: true };
const OURS = ACCENTS[0]!.value;

/** Has the window drawn in another accent, as the desktop would: by the inspect interface. */
function chooseAccent(color: string | null): void {
  const path = process.env.KIT_INSPECT;
  if (!path) return;
  const socket = createConnection(path, () => socket.end(`${JSON.stringify({ op: "accent", color })}\n`));
  socket.on("error", () => {});
  socket.resume();
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
  p-3
  items-start
`;

const Titles = tiwi(Row)`
  gap-2
  px-3
`;

const Title = tiwi.text`
  w-[164px]
  ps-2.5
  text-sm
  font-semibold
  text-primary
`;

const Block = tiwi(Column)`
  gap-1
  p-3
  rounded-xl
  corner-continuous
  bg-surface-1
`;

const Caption = tiwi.text`
  ps-2.5
  text-xs
  text-secondary
`;

const Tables = tiwi(Row)`
  gap-2
`;

const Pane = tiwi(Column)`
  w-[164px]
  h-[284px]
`;

//
// Component.
//

const Round: FC = () => {
  const [accent, setAccent] = useState(OURS);

  useEffect(() => {
    chooseAccent(accent === OURS ? null : accent);
    return () => chooseAccent(null);
  }, [accent]);

  return (
    <Preview>
      <Page>
        <SegmentedControl label="Accent color" options={ACCENTS} value={accent} onChange={setAccent} />
        <Titles>
          {OPTIONS.map(option => <Title key={option.id}>{option.title}</Title>)}
        </Titles>
        {STATES.map(state => (
          <Block key={state.title} appearance={state.appearance}>
            <Caption>{state.title}</Caption>
            <view inactive={state.isBehind}>
              <SelectionLookContext.Provider value={FOCUSED}>
                <Tables>
                  {OPTIONS.map(option => (
                    <Pane key={option.id}>
                      <Table label={option.title} rows={ROWS} rowKey={item => item.name} columns={COLUMNS} defaultSelected={SELECTED}
                        selectedIcons={option.id} className="grow" />
                    </Pane>
                  ))}
                </Tables>
              </SelectionLookContext.Provider>
            </view>
          </Block>
        ))}
      </Page>
    </Preview>
  );
};

//
// Entries.
//

export const IconsOnSelectedRows = entry("Icons on selected rows", () => <Fakes fakes={approvedIconFakes()}><Round /></Fakes>,
  { group: "Rounds", size: "content", moving: true });
