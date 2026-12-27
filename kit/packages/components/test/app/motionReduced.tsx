// Travel with Reduce Motion (T1724), and the setting as an app is told it: the fixture of the
// behaviour part `motion-reduced` (../motion_reduced.py). Each button makes one change.
import { useEffect, useState, type FC } from "react";
import { render, useIsMotionReduced } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface ButtonProps {
  readonly id: string;
  readonly onPress: () => void;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-3
  w-full
  h-full
`;

const Buttons = tiwi.view`
  flex
  flex-row
  gap-2
`;

const ButtonBox = tiwi.view`
  h-6
  px-2
  rounded
  bg-gray-200
`;

const Caption = tiwi.text`
  text-xs
`;

const Lane = tiwi.view`
  relative
  h-7
`;

// A bar out of sight above its lane, or in it: the task's smallest example.
const Bar = tiwi.view`
  absolute
  left-0
  w-24
  h-7
  bg-blue-500
  motion-move

  ${{
    down: {
      yes: `
        top-0
      `,
      no: `
        -top-7
      `,
    },
    faded: `opacity-50`,
  }}
`;

const Still = tiwi.view`
  absolute
  left-0
  w-24
  h-7
  bg-blue-500
  motion-state

  ${{
    down: {
      yes: `
        top-0
      `,
      no: `
        -top-7
      `,
    },
  }}
`;

const Square = tiwi.view`
  absolute
  top-0
  w-7
  h-7
  bg-blue-500
  motion-move

  ${{
    at: {
      start: `
        left-0
      `,
      middle: `
        left-40
      `,
      far: `
        left-80
      `,
    },
    fading: `enter-fade`,
  }}
`;

const Dragged = tiwi.view`
  w-16
  h-7
  rounded
  bg-blue-300
  motion-move
`;

//
// Component.
//

const Button: FC<ButtonProps> = props => {
  const { id, onPress } = props;

  return (
    <ButtonBox testID={id} role="button" aria-label={id} onPress={onPress}>
      <Caption>{id}</Caption>
    </ButtonBox>
  );
};

const App: FC = () => {
  const isReduced = useIsMotionReduced();
  const [isDown, setIsDown] = useState(false);
  const [isFar, setIsFar] = useState(false);
  const [step, setStep] = useState<number>();
  const [entering, setEntering] = useState<"no" | "new" | "moved">("no");

  // A place that changes at every frame for half a second.
  useEffect(() => {
    if (step === undefined || step >= 30) return;
    const timer = setTimeout(() => setStep(step + 1), 16);
    return () => clearTimeout(timer);
  }, [step]);
  // Moved while its entrance is under way.
  useEffect(() => {
    if (entering !== "new") return;
    const timer = setTimeout(() => setEntering("moved"), 30);
    return () => clearTimeout(timer);
  }, [entering]);

  const down = isDown ? "yes" : "no";
  return (
    <Page>
      <Caption testID="told">{isReduced ? "told: reduced" : "told: full"}</Caption>
      <Buttons>
        <Button id="move" onPress={() => setIsDown(d => !d)} />
        <Button id="far" onPress={() => setIsFar(f => !f)} />
        <Button id="sweep" onPress={() => setStep(0)} />
        <Button id="enter" onPress={() => setEntering(e => (e === "no" ? "new" : "no"))} />
      </Buttons>
      <Lane>
        <Bar testID="bar" $down={down} />
      </Lane>
      <Lane>
        <Bar testID="faded" $down={down} $faded />
      </Lane>
      <Lane>
        <Still testID="still" $down={down} />
      </Lane>
      <Lane>
        <Square testID="far-bar" $at={isFar ? "far" : "start"} />
      </Lane>
      <Lane>
        <Square testID="swept" style={{ abs: [(step ?? 0) * 8, 0, null, null] }} />
      </Lane>
      <Lane>
        {entering !== "no" && <Square testID="late" $fading $at={entering === "moved" ? "middle" : "start"} />}
      </Lane>
      <Dragged testID="drag" role="button" aria-label="drag" drag={{ axis: "x" }} />
    </Page>
  );
};

render(<App />);
