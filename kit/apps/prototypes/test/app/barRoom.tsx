// How the menu bar gives out its room (desktop/barTry.tsx, T606) under test (test/bar_room.py):
// the design round's live screen with its own controls, the bar alone over the wallpaper.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { BarTry } from "../../desktop/barTry.tsx";

//
// Style.
//

const Layout = tiwi.view`
  w-full
  h-full
  p-2
  bg-surface-1
`;

//
// Component.
//

const App: FC = () => (
  <Layout>
    <BarTry isLive={false} isBarAlone />
  </Layout>
);

render(<App />);
