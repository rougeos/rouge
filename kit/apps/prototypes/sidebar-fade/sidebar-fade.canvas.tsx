// Sidebar: scroll fade, T149 and T539. The owner (2026-12-18): "a scroll-fade effect like we
// have in [the reference app] for a window sidebar", and (2026-12-22): "we should scrollfade in all
// sidebars". The sidebar's rows fade to transparent toward its top and bottom instead of meeting a
// hard edge: an alpha fade of the rows themselves, so over a translucent sidebar what is behind the
// window shows through the faded part. On the opaque sidebar (the unified layout's chrome tone) and
// on a translucent sidebar material (the desktop example's material A, T127) over a colorful
// backdrop; light and dark follow the canvas's appearance.
import { entry } from "@rouge-kit/canvas";
import type { ScrollPlace } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";
import {
  archive, clock, cloud, download, fileText, folder, hardDrive, house, image, inbox, send, star, trash,
} from "@rouge-kit/icons";
import { Sidebar, WindowChromeContext, WindowContent, WindowFrame, type SidebarSection } from "@rouge-kit/components";
import { Poster } from "../materials/poster.tsx";
import { MATERIAL } from "../materials/material.ts";

//
// Constants.
//

const GROUP = "Components/Sidebar";
const W = 440, H = 400;

const ICONS = [house, clock, fileText, folder, download, inbox, star, send, archive, trash, hardDrive, cloud, image];
const NAMES = ["Favorites", "Projects", "Mailboxes", "Shared", "Locations", "Tags", "Archive"];
// Seven sections of seven rows: about 1,500 points of rows in a list of about 350, so the list
// scrolls well past both ends.
export const FADE_SECTIONS: SidebarSection[] = NAMES.map((title, s) => ({
  id: `s${s}`, title,
  items: Array.from({ length: 7 }, (_, i) => ({ id: `s${s}-r${i}`, label: `${title} ${i + 1}`, icon: ICONS[(s * 7 + i) % ICONS.length]! })),
}));

//
// Props.
//

interface WinProps {
  readonly testID: string;
  readonly at?: ScrollPlace;
}

interface FadesProps {
  /** Where both lists start scrolled to. */
  readonly at?: ScrollPlace;
}

//
// Style.
//

const Note = tiwi.text`
  w-[900px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Caption = tiwi.text`
  text-xs
  font-semibold
  text-secondary
`;

const Body = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  min-h-0
`;

// The pane gives the sidebar no room above: its list starts on the panel's top, its rows on that
// line (T167, T298).
const SidePane = tiwi.view`
  flex
  flex-col
  w-[200px]
  shrink-0
  h-full
`;

const Placeholder = tiwi.text`
  m-4
  text-xs
  text-secondary
  whitespace-normal
`;

const Pair = tiwi.view`
  flex
  flex-row
  gap-6
`;

const Stack = tiwi.view`
  flex
  flex-col
  gap-1.5
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-4
`;

const Backdrop = tiwi.view`
  relative
  p-6
  rounded-xl
  overflow-hidden
`;

//
// Component.
//

const Win: FC<WinProps> = props => {
  const { testID, at } = props;
  return (
    <WindowFrame title="Scroll fade" layout="unified" width={W} height={H} testID={testID}>
      <Body role="none">
        <SidePane role="none">
          <Sidebar label="Scroll fade" sections={FADE_SECTIONS} defaultSelected="s2-r3" initialScroll={at} testID={`${testID}-sidebar`} />
        </SidePane>
        <WindowContent testID={`${testID}-content`}><Placeholder>The content panel</Placeholder></WindowContent>
      </Body>
    </WindowFrame>
  );
};

// Both sidebars, starting at `at`: the three entries below show the fade at the top, in the middle
// and at the end without scrolling by hand (an off-screen render shows them too).
const Fades: FC<FadesProps> = props => {
  const { at } = props;
  return (
    <Page>
      <Note>Every sidebar's scroll fade. At each end the full fade is 12% of the list's height, at most 40 pt; resting at an end, the fade there is 4 pt; scrolled away from it, the fade grows to full over the first 96 pt, on an ease-in-out curve of the offset, and the far end shrinks back to 4 pt over its last 96 pt. It follows the scroll frame for frame and never moves on its own. The rows themselves fade to transparent (an alpha mask, not a color laid over them): on the translucent sidebar, the backdrop shows through the faded rows. The scroll bar is not faded; it ends 2 pt inside the content panel's top and bottom lines. A row the keyboard moves to stops clear of the full fade. The rows start on the panel's top line, so a selected first row with no title above it has the top 4 pt of its highlight softened at rest.</Note>
      <Pair>
        <Stack><Caption>Opaque sidebar</Caption><Win testID="sf-opaque" at={at} /></Stack>
        <Stack>
          <Caption>Translucent sidebar over a backdrop</Caption>
          <Backdrop style={{ w: W + 48, h: H + 48 }}>
            <Poster w={W + 48} h={H + 48} seed={3} label="Scroll fade" />
            <WindowChromeContext.Provider value={{ material: MATERIAL }}>
              <Win testID="sf-material" at={at} />
            </WindowChromeContext.Provider>
          </Backdrop>
        </Stack>
      </Pair>
    </Page>
  );
};

const SIZE: [number, number] = [2 * W + 24 + 96, H + 220];
export const SidebarScrollFade = entry("Sidebar: scroll fade", () => <Fades />, { group: GROUP, size: SIZE });
export const SidebarScrollFadeMiddle = entry("Sidebar: scroll fade, scrolled to the middle", () => <Fades at={{ row: "s3-r0" }} />, { group: GROUP, size: SIZE });
export const SidebarScrollFadeEnd = entry("Sidebar: scroll fade, scrolled to the end", () => <Fades at="end" />, { group: GROUP, size: SIZE });
