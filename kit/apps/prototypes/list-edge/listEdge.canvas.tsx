// T1953, a design round: how much room a row brought into view keeps from the list's end. The same
// list with no padding, with its own (3 pt, today) and with 8 pt, and Files' chooser (T644) as it is:
// press a row that is half out of view, or go there with the arrow keys. The room is the list's
// padding, so each last row ends where a row brought into view does. The two files beside this one
// are the chooser's, copied from kit/t644-file-types. All of this goes once the owner has chosen.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { eye, fileText } from "@rouge-kit/icons";
import { Column, List, Row, type ListItem } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { APP_SETS, type LauncherApp } from "../app-grid/apps.ts";
import { AppChoiceList } from "./appChoiceList.tsx";

//
// Constants.
//

const ITEMS: ListItem[] = Array.from({ length: 30 }, (_, i) => ({ id: `f${i + 1}`, title: `Invoice ${i + 1}`, icon: fileText }));

const ROOMS = [
  { padding: 0, title: "None" },
  { padding: 3, title: "3 pt, the list’s own (today)" },
  { padding: 8, title: "8 pt" },
] as const;

/** Six rows and a half of 24 pt under the padding above them, so that one is cut at the end. */
const ROWS_SHOWN = 156;

const PREVIEW: LauncherApp = { id: "preview", name: "Preview", icon: eye, tint: "teal", category: "system" };
const APPS = [PREVIEW, ...APP_SETS.everyday.apps];
const SUGGESTED = APPS.filter(a => ["preview", "books", "quill"].includes(a.id));
const OTHERS = APPS.filter(a => !SUGGESTED.includes(a));

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-5
  p-5
  w-full
  h-full
  bg-surface-2
  dark:bg-surface-1
`;

const Sample = tiwi(Column)`
  w-[200px]
  gap-2
  shrink-0
`;

const Caption = tiwi.text`
  text-xs
  font-semibold
  text-secondary
`;

const Frame = tiwi.view`
  flex
  flex-col
  w-full
  border-hairline
  border-line-1
  bg-surface-1
  dark:bg-surface-2
`;

const Dialog = tiwi(Column)`
  w-[320px]
  gap-3
  p-4
  shrink-0
  rounded-2xl
  corner-continuous
  border-hairline
  border-line-1
  bg-surface-1
  dark:bg-surface-2
`;

//
// Component.
//

const Chooser: FC = () => {
  const [chosen, setChosen] = useState<string>("preview");

  return (
    <AppChoiceList
      suggested={SUGGESTED}
      others={OTHERS}
      defaultId="preview"
      defaultNote="Default"
      chosen={chosen}
      room={268}
      testID="edge-apps"
      onChoose={setChosen}
      onOpen={setChosen}
    />
  );
};

export const RowAtTheEdge = entry("List: a row at the edge", () => (
  <Layout>
    {ROOMS.map(({ padding, title }) => (
      <Sample key={padding}>
        <Caption>{title}</Caption>
        <Frame style={{ h: ROWS_SHOWN + padding + 1 }}>
          <List label={title} items={ITEMS} defaultSelected={["f3"]} roundPadding={padding} testID={`edge-${padding}`} />
        </Frame>
      </Sample>
    ))}
    <Dialog>
      <Caption>Files, Open With (4 pt)</Caption>
      <Chooser />
    </Dialog>
  </Layout>
), { group: "Components/List and Table", size: [1020, 380] });
