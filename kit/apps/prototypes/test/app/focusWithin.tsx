// The focus entering and leaving a part of a window, under test (test/behaviour.py,
// focus_within_checks; T203): a group that listens with `onFocusWithin` around two buttons, a
// second that listens around one button that removes itself when pressed, and a button outside
// them. Each group's events are written down in order in a line of text the checks read: "+" when
// the focus enters, "-" when it leaves.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row } from "@rouge-kit/components";

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  h-full
  items-start
  gap-4
  p-6
  bg-surface-1
`;

const Group = tiwi(Row)`
  gap-2
  p-3
  bg-surface-2
`;

const Log = tiwi.text`
  text-xs
`;

//
// Component.
//

const App: FC = () => {
  const [log, setLog] = useState("");
  const [loneLog, setLoneLog] = useState("");
  const [hasGone, setHasGone] = useState(false);
  return (
    <Layout>
      <Group role="group" aria-label="Group" onFocusWithin={isWithin => setLog(l => l + (isWithin ? "+" : "-"))} testID="fw-group">
        <Button testID="fw-one">One</Button>
        <Button testID="fw-two">Two</Button>
      </Group>
      <Group role="group" aria-label="Lone" onFocusWithin={isWithin => setLoneLog(l => l + (isWithin ? "+" : "-"))} testID="fw-lone">
        {hasGone ? null : <Button testID="fw-gone" onPress={() => setHasGone(true)}>Remove Me</Button>}
      </Group>
      <Button testID="fw-outside">Outside</Button>
      <Log testID="fw-log">{log || "nothing"}</Log>
      <Log testID="fw-lone-log">{loneLog || "nothing"}</Log>
    </Layout>
  );
};

render(<App />);
