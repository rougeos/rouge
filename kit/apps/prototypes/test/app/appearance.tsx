// A part of a window in the other appearance, under test (test/behaviour.py, appearance_checks;
// T225): the same three controls of the library, a switch that is on, a button and a select, in
// two boxes on the window's surface, the first marked `appearance="dark"`. The checks see that in
// a light window the first box is drawn as the second is in a dark window, and that the select's
// list, opened from inside the first box, is a dark menu in a light window.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, Select, Switch } from "@rouge-kit/components";

//
// Constants.
//

const OPTIONS = [{ value: "one", label: "First" }, { value: "two", label: "Second" }];

//
// Style.
//

const Layout = tiwi(Row)`
  w-full
  h-full
  items-start
  gap-6
  p-6
  bg-surface-1
`;

const Box = tiwi(Column)`
  w-[220px]
  items-start
  gap-3
  p-4
  bg-surface-1
`;

//
// Component.
//

const App: FC = () => (
  <Layout>
    {(["island", "plain"] as const).map(k => (
      <Box key={k} appearance={k === "island" ? "dark" : undefined} testID={`appearance-${k}`}>
        <Switch label="Wi-Fi" isInitiallyChecked testID={`appearance-${k}-switch`} />
        <Button testID={`appearance-${k}-button`}>Button</Button>
        <Select label="Choice" options={OPTIONS} defaultValue="one" testID={`appearance-${k}-select`} />
      </Box>
    ))}
  </Layout>
);

render(<App />);
