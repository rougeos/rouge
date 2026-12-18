// The system change overlay under test (test/behaviour.py, overlay_checks): each of its three
// boxes over a window's content, between two buttons that take the focus, so that the checks
// can see that Tab never lands in it and that it says its value as a status.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { volume2 } from "@rouge-kit/icons";
import { Button, Column, Row } from "@rouge-kit/components";
import { SystemOverlay } from "../../desktop/systemOverlay.tsx";

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  h-full
  gap-6
  p-6
  bg-surface-1
`;

const Overlays = tiwi(Row)`
  items-center
  gap-6
`;

//
// Component.
//

const App: FC = () => (
  <Layout>
    <Button testID="overlay-before">Before</Button>
    <Overlays>
      <SystemOverlay design="pill" announcement="Volume, 56%" icon={volume2} level={9 / 16} label={undefined} testID="overlay-pill" />
      <SystemOverlay design="square" announcement="Volume, 56%" icon={volume2} level={9 / 16} label={undefined} testID="overlay-square" />
      <SystemOverlay design="bar" announcement="Output: Headphones, volume 44%" icon={volume2} level={7 / 16} label="Headphones" testID="overlay-bar" />
    </Overlays>
    <Button testID="overlay-after">After</Button>
  </Layout>
);

render(<App />);
