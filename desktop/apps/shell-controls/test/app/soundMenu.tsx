// The bar's sound item and the column's Sound tile over the system helper and its stand-in sound
// server (test/sound_menu.py, T2222): the app's own controller, menu and slider row.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { SoundStatus } from "../../../shell-menubar/src/soundStatus.tsx";
import { SoundTile } from "../../src/soundTile.tsx";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  items-start
  gap-8
  p-4
`;

// The bar's black, which the item is drawn on.
const Bar = tiwi.view`
  flex
  flex-row
  justify-end
  w-[360px]
  h-7
  bg-black
`;

//
// Component.
//

const App: FC = () => (
  <Page>
    <Bar role="none">
      <SoundStatus />
    </Bar>
    <SoundTile toggleRef={() => undefined} testID="tile" />
  </Page>
);

render(<App />);
