// A quick tile that is on and one that is off, each with a menu, on the column's black
// (test/card_menu.py, T2373). The swatches beside them are the arrow's two looks, at rest and
// pressed, drawn from the same colors, for the check to compare pixels with.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { wifi } from "@rouge-kit/icons";
import { QuickTile } from "../../src/quickTile.tsx";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-3
  size-full
  p-4
  bg-black
`;

const Line = tiwi.view`
  flex
  flex-row
  gap-3
`;

const Swatches = tiwi.view`
  flex
  flex-row
  gap-3
  grow
  items-end
`;

const OnRest = tiwi.view`
  size-6
  bg-accent
`;

// The tile's accent under the arrow's shade.
const OnPressed = tiwi.view`
  size-6
  bg-accent
`;

const OnShade = tiwi.view`
  size-full
  bg-black/12
`;

const OffRest = tiwi.view`
  size-6
  bg-fill-2
`;

const OffPressed = tiwi.view`
  size-6
  bg-fill-3
`;

//
// Component.
//

const App: FC = () => (
  <Page role="none" appearance="dark">
    <Line role="none">
      {(["on", "off"] as const).map(state => (
        <QuickTile
          key={state}
          label={state}
          status={state}
          icon={wifi}
          state={state}
          isFixedWidth
          testID={state}
          menuLabel={`${state} options`}
          menu={[{ value: "pick", label: "Pick" }]}
          onToggle={() => undefined}
          onMenu={() => undefined}
        />
      ))}
    </Line>
    <Swatches role="none">
      <OnRest testID="on-rest" />
      <OnPressed testID="on-pressed">
        <OnShade />
      </OnPressed>
      <OffRest testID="off-rest" />
      <OffRest role="none">
        <OffPressed testID="off-pressed" />
      </OffRest>
    </Swatches>
  </Page>
);

render(<App />);
