// The quick launcher under test (test/behaviour.py, launcher_checks): candidate A's panel, live,
// with a button that opens it again after it closed, a switch for the late files (1.5 s after the
// apps here, so that the check's keys land before them; the canvas's knob is 150 ms), and the row
// last opened written out as "title|answer|row|action".
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, Text } from "@rouge-kit/components";
import { LauncherPanel } from "../../launcher/launcherPanel.tsx";
import { useLauncher, type Opened } from "../../launcher/useLauncher.ts";

//
// Props.
//

interface LiveProps {
  readonly isLate: boolean;
  readonly onOpen: (opened: Opened) => void;
  readonly onClose: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  h-full
  gap-4
  p-6
  bg-surface-1
`;

const Buttons = tiwi(Row)`
  items-center
  gap-3
`;

//
// Component.
//

const Live: FC<LiveProps> = props => {
  const { isLate, onOpen, onClose } = props;
  const l = useLauncher({ emptyShows: "nothing", fileDelayMs: isLate ? 1500 : 0, onOpen, onClose });

  return (
    <LauncherPanel
      design="center"
      text={l.text}
      answer={l.answer}
      selectedId={l.selectedId}
      shouldAutoFocus
      testID="launcher"
      onChangeText={l.setText}
      onKey={l.onKey}
      onPress={l.openRow}
    />
  );
};

const App: FC = () => {
  const [isOpen, setIsOpen] = useState(true);
  const [isLate, setIsLate] = useState(false);
  const [opened, setOpened] = useState("none");
  const open = (o: Opened) => {
    setOpened(`${o.item.title}|${o.seq}|${o.row}|${o.action}`);
    setIsOpen(false);
  };

  return (
    <Layout>
      <Buttons>
        <Button testID="launcher-reopen" onPress={() => setIsOpen(true)}>Open</Button>
        <Button testID="launcher-late-toggle" onPress={() => setIsLate(!isLate)}>{isLate ? "Late" : "At once"}</Button>
        <Text aria-label={`out-opened=${opened}`} testID="out-opened">{opened}</Text>
        <Text aria-label={`out-open=${isOpen ? "yes" : "no"}`} testID="out-open">{isOpen ? "open" : "closed"}</Text>
      </Buttons>
      {isOpen ? <Live isLate={isLate} onOpen={open} onClose={() => setIsOpen(false)} /> : null}
    </Layout>
  );
};

render(<App />);
