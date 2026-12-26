// Names too long for their rows, cut by an ellipsis (today) or a fade (T1626): a sidebar, a list
// and a table as the standard windows hold them, on the opaque sidebar and over the material.
import { useState, type FC } from "react";
import {
  List, NameFadeContext, SegmentedControl, SelectionLookContext, Sidebar, Table, WindowChromeContext, WindowContent,
  WindowFrame, type ListItem, type SidebarSection, type TableColumn,
} from "@rouge-kit/components";
import { fileText, folder } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { MATERIAL } from "../materials/material.ts";
import { Poster } from "../materials/poster.tsx";

//
// Types.
//

interface Document {
  readonly id: string;
  readonly name: string;
  readonly folder: string;
  readonly size: string;
}

//
// Constants.
//

// The window's width, and its sidebar's: normal and narrow.
const WIDTHS = {
  normal: { window: 820, sidebar: 230 },
  narrow: { window: 620, sidebar: 160 },
} as const;
const HEIGHT = 360;

const SECTIONS: SidebarSection[] = [
  {
    id: "places", title: "Places", items: [
      { id: "home", label: "Home", icon: folder },
      { id: "plans", label: "Quarterly planning and budget reviews", icon: folder },
      { id: "photos", label: "Photographs from the northern coast trip", icon: folder, badge: 128 },
      { id: "music", label: "Music", icon: folder },
      { id: "he", label: "תמונות מהטיול המשפחתי בצפון הארץ", icon: folder },
    ],
  },
  {
    id: "shared", title: "Shared with the neighborhood garden committee", items: [
      { id: "minutes", label: "Minutes", icon: folder },
      { id: "seeds", label: "Seed orders and planting calendar for spring", icon: folder, badge: 3 },
      { id: "ar", label: "صور من رحلة العائلة إلى الساحل الشمالي", icon: folder },
    ],
  },
];

const CONVERSATIONS: readonly ListItem[] = [
  { id: "club", title: "Northern Hills Night Sky and Astronomy Club", subtitle: "Clear weather is forecast, so we meet on the hill at eight.", avatar: "NH", accessory: "4:40 PM" },
  { id: "ada", title: "Ada Fornell", subtitle: "Plans for the garden day", avatar: "AF", accessory: "2:15 PM" },
  { id: "hall", title: "Community Hall volunteers and helpers", subtitle: "We still need one person for the bicycle stand.", avatar: "CH", accessory: "Monday", badge: 3, badgeLabel: "3 unread" },
  { id: "he", title: "ועד הגינה הקהילתית של שכונת הפרדסים", subtitle: "נפגשים ביום ראשון בבוקר ליד השער הראשי של הגינה", avatar: "וג", accessory: "1/8/26" },
  { id: "eli", title: "Eli Marsh", subtitle: "Talk soon.", avatar: "EM", accessory: "1/6/26" },
];

const DOCUMENTS: readonly Document[] = [
  { id: "a", name: "Notes from the annual general meeting of members, with the treasurer's report and the plans for spring", folder: "Committee papers and correspondence", size: "48 KB" },
  { id: "b", name: "Recipes", folder: "Home", size: "12 KB" },
  { id: "c", name: "A walking guide to the lighthouse and the old pier", folder: "Photographs from the northern coast", size: "2.1 MB" },
  { id: "d", name: "דוח שנתי מפורט של ועד הגינה הקהילתית", folder: "מסמכים משותפים של השכונה", size: "310 KB" },
  { id: "e", name: "Budget", folder: "Quarterly planning and reviews", size: "9 KB" },
];

// A file's name keeps its end (T861): its column cuts the middle, with either choice.
const FILES: readonly Document[] = [
  { id: "f", name: "North coast survey of the dunes, the cliff paths and the old sea wall, with every measurement rev 2.pdf", folder: "Surveys", size: "4.8 MB" },
];

const COLUMNS: TableColumn<Document>[] = [
  { id: "name", title: "Name", value: d => d.name, flex: 3, icon: () => fileText },
  { id: "folder", title: "Folder", value: d => d.folder, flex: 2 },
  { id: "size", title: "Size", value: d => d.size, width: 64, isNumeric: true },
];

const FILE_COLUMNS: TableColumn<Document>[] = [
  { id: "name", title: "File name", value: d => d.name, flex: 3, icon: () => fileText, cut: "middle" },
  { id: "size", title: "Size", value: d => d.size, width: 64, isNumeric: true },
];

//
// Props.
//

interface LongNamesProps {
  readonly defaultCut?: "ellipsis" | "all" | "names";
  readonly defaultWidth?: keyof typeof WIDTHS;
  readonly defaultGround?: "opaque" | "material";
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-4
`;

const Switches = tiwi.view`
  flex
  flex-row
  gap-4
`;

const Windows = tiwi.view`
  flex
  flex-col
  gap-6
`;

const Ground = tiwi.view`
  relative
  p-6
  rounded-xl
  overflow-hidden
`;

const Body = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  min-h-0
`;

const SidePane = tiwi.view`
  flex
  flex-col
  shrink-0
  h-full
  min-h-0
`;

const Stack = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  min-h-0
`;

//
// Component.
//

export const LongNames: FC<LongNamesProps> = props => {
  const { defaultCut = "all", defaultWidth = "normal", defaultGround = "opaque" } = props;
  const [cut, setCut] = useState(defaultCut);
  const [width, setWidth] = useState(defaultWidth);
  const [ground, setGround] = useState(defaultGround);
  const size = WIDTHS[width];
  const isOverMaterial = ground === "material";

  return (
    <Page role="none">
      <Switches role="none">
        <SegmentedControl label="Long names" options={[{ value: "ellipsis", label: "Ellipsis (Today)" }, { value: "all", label: "Fade" }, { value: "names", label: "Fade Names Only" }]} value={cut} onChange={setCut} testID="names-cut" />
        <SegmentedControl label="Width" options={[{ value: "normal", label: "Normal" }, { value: "narrow", label: "Narrow" }]} value={width} onChange={setWidth} testID="names-width" />
        <SegmentedControl label="Ground" options={[{ value: "opaque", label: "Opaque" }, { value: "material", label: "Material" }]} value={ground} onChange={setGround} testID="names-ground" />
      </Switches>
      <Ground role="none" style={{ w: size.window + 48, h: 2 * HEIGHT + 72 }}>
        {isOverMaterial ? <Poster w={size.window + 48} h={2 * HEIGHT + 72} seed={3} label="Long names" /> : undefined}
        <WindowChromeContext.Provider value={isOverMaterial ? { material: MATERIAL } : {}}>
          <SelectionLookContext.Provider value={{ focus: true }}>
            <NameFadeContext.Provider value={cut === "ellipsis" ? "none" : cut}>
              {/* The rows are templates, made once: built again when the choice changes. */}
              <Windows key={cut} role="none">
                <WindowFrame title="Conversations" layout="unified" width={size.window} height={HEIGHT} testID="names-chat">
                  <Body role="none">
                    <SidePane role="none" style={{ w: size.sidebar + 40 }}>
                      <List label="Conversations" items={CONVERSATIONS} defaultSelected={["club"]} accessoryPlacement="title" look="accent" isInSidebar className="grow min-h-0" testID="names-chat-list" />
                    </SidePane>
                    <WindowContent testID="names-chat-content">
                      <Stack role="none">
                        <Table label="Documents" rows={DOCUMENTS} rowKey={d => d.id} columns={COLUMNS} defaultSelected={["c"]} testID="names-table" />
                      </Stack>
                    </WindowContent>
                  </Body>
                </WindowFrame>
                <WindowFrame title="Folders" layout="unified" width={size.window} height={HEIGHT} testID="names-files">
                  <Body role="none">
                    <SidePane role="none" style={{ w: size.sidebar }}>
                      <Sidebar label="Folders" sections={SECTIONS} defaultSelected="photos" testID="names-sidebar" />
                    </SidePane>
                    <WindowContent testID="names-files-content">
                      <Stack role="none">
                        <List label="Folders" items={DOCUMENTS.map(d => ({ id: d.id, title: d.name, icon: fileText, accessory: d.size }))} defaultSelected={["c"]} testID="names-list" />
                        <Table label="Files" rows={FILES} rowKey={d => d.id} columns={FILE_COLUMNS} testID="names-file-table" />
                      </Stack>
                    </WindowContent>
                  </Body>
                </WindowFrame>
              </Windows>
            </NameFadeContext.Provider>
          </SelectionLookContext.Provider>
        </WindowChromeContext.Provider>
      </Ground>
    </Page>
  );
};
