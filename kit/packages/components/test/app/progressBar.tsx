// The progress bar in motion (test/progress_bar.py). One bar, 400 points wide (`bar`), on white, and
// beside it an invisible marker (`said`) as wide as the share the app has given, in points, so that
// every frame says both what was measured and what is drawn. Buttons:
//   run    a share of 0.1, then 0.1 more each second up to 0.6, and nothing further
//   done   the whole share
//   back   a share of 0.2
//   unknown   the total is not known; the app then renders again every 300 ms with new texts
import { useEffect, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, ProgressBar, Row } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi(Column)`
  gap-4
  p-4
  bg-white
  w-full
  h-full
`;

//
// Component.
//

const App: FC = () => {
  const [share, setShare] = useState<number | undefined>(0);
  const [isRunning, setIsRunning] = useState(false);
  const [beat, setBeat] = useState(0);

  useEffect(() => {
    if (!isRunning) return;
    let step = 0;
    const next = () => {
      step += 1;
      setShare(step / 10);
      if (step === 6) setIsRunning(false);
    };
    next();
    const timer = setInterval(next, 1000);
    return () => clearInterval(timer);
  }, [isRunning]);

  useEffect(() => {
    if (share !== undefined) return;
    const timer = setInterval(() => setBeat((n) => n + 1), 300);
    return () => clearInterval(timer);
  }, [share]);

  return (
    <Page>
      <view testID="track" style={{ w: 400 }}>
        <ProgressBar label={`Copying ${beat}`} value={share} testID="bar" />
      </view>
      <view testID="said" role="none" style={{ w: 400 * (share ?? 0), h: 2 }} />
      <Row className="gap-2">
        <Button testID="run" onPress={() => setIsRunning(true)}>Run</Button>
        <Button testID="done" onPress={() => setShare(1)}>Done</Button>
        <Button testID="back" onPress={() => setShare(0.2)}>Back</Button>
        <Button testID="unknown" onPress={() => setShare(undefined)}>Unknown</Button>
      </Row>
    </Page>
  );
};

render(<App />);
