// A surface that takes the focus, as a web view's does, with no producer behind it, for the check
// that no focus ring goes around it (test/menu_ring.py).
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi(Column)`
  p-6
  w-full
  h-full
  bg-surface-1
`;

//
// Component.
//

const App: FC = () => (
  <Page>
    <surface source="none" focusable aria-label="Surface" testID="surface" style={{ w: "full", h: 160 }} />
  </Page>
);

render(<App />);
