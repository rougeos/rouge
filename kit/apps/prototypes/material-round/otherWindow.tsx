// Another maker's window in T1604: its bar is the desktop's own, on the same material as ours (T828),
// and all under it is the app's. Here a white page, in light and in dark, which is also the hardest
// ground for a dark window in front of it.
import type { FC, RefObject } from "react";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Column, Toolbar, WindowChromeContext, WindowFrame } from "@rouge-kit/components";
import type { Paint } from "./material-choices.ts";

//
// Constants.
//

/** The page's lines of text: the share of the page's width each takes. */
const LINES = [0.92, 0.97, 0.9, 0.95, 0.6, 0, 0.94, 0.98, 0.91, 0.96, 0.93, 0.42, 0, 0.95, 0.9, 0.97, 0.7];

//
// Props.
//

interface OtherWindowProps {
  readonly width: number;
  readonly height: number;
  readonly material: Paint;
  readonly isActive: boolean;
  readonly barRef: RefObject<HostNode | null>;
  readonly testID: string;
}

//
// Style.
//

const Title = tiwi.text`
  text-xs
  font-semibold
  text-primary
  inactive:text-secondary
  dark:inactive:text-white/68
`;

const Page = tiwi(Column)`
  grow
  h-full
  gap-2.5
  px-16
  pt-10
  bg-white
  overflow-hidden
`;

const PageTitle = tiwi.view`
  h-4
  w-56
  mb-3
  shrink-0
  rounded-sm
  bg-black/70
`;

const Line = tiwi.view`
  h-1.5
  shrink-0
  rounded-full
  bg-black/25
`;

//
// Component.
//

export const OtherWindow: FC<OtherWindowProps> = props => {
  const { width, height, material, isActive, barRef, testID } = props;
  const room = width - 128;

  return (
    <WindowChromeContext.Provider value={{ material, barRef }}>
      <WindowFrame title={t`Another App`} layout="unified" width={width} height={height} isActive={isActive} testID={testID} toolbar={<Toolbar label={t`Another App`}><Title><Tr>Another App</Tr></Title></Toolbar>}>
        <Page role="none">
          <PageTitle role="none" />
          {LINES.map((share, i) => <Line key={i} role="none" style={{ w: room * share }} />)}
        </Page>
      </WindowFrame>
    </WindowChromeContext.Provider>
  );
};
