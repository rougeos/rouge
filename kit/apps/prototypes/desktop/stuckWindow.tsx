// Over the window of an app that does not answer (T662): the compositor's dark layer and spinner
// (desktop/compositor/docs/window-frames.md: black at 35%, 32 pt), and, once the person has pressed
// the window, the question on it: wait, or end the app. The window may draw its own frame, so its
// close button is as dead as the rest of it; a press anywhere is what still works (the owner,
// 2026-12-26: "The message on click of a stuck app: yes.").
//
// The spinner is a stand-in: a new standard one is to be designed (the owner, the same day). It
// stops after 10 seconds, as the dock's does (T780): a stuck app must not keep the screen drawing.
import { useEffect, useState, type FC } from "react";
import { loaderCircle } from "@rouge-kit/icons";
import { Dialog, Icon, Preview } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { notAnswering } from "./app-states.ts";

//
// Constants.
//

/** Whole turns, of a second each: it stops where it began. */
const TURNS_MS = 10_000;

//
// Props.
//

interface StuckWindowProps {
  readonly name: string;
  /** The question is on the window. */
  readonly isAsking: boolean;
  readonly testID: string;
  readonly onPress: () => void;
  readonly onWait: () => void;
  readonly onForceQuit: () => void;
}

//
// Style.
//

const Layer = tiwi.view`
  absolute
  inset-0
  flex
  items-center
  justify-center
  overflow-hidden
  rounded-window
  corner-continuous
  text-white

  ${{
    dark: "bg-black/35",
  }}
`;

const Spinner = tiwi.view`
  ${{
    turning: "animate-spin",
  }}
`;

//
// Component.
//

export const StuckWindow: FC<StuckWindowProps> = props => {
  const { name, isAsking, testID, onPress, onWait, onForceQuit } = props;
  const [isTurning, setTurning] = useState(true);
  useEffect(() => {
    const timer = setTimeout(() => setTurning(false), TURNS_MS);
    return () => clearTimeout(timer);
  }, []);

  if (isAsking) {
    return (
      <Layer role="none">
        <Preview>
          <Dialog
            title={t`Not Answering`}
            description={t`${name} is not answering. You can wait for it, or force it to quit. What it has not saved is then lost.`}
            confirmLabel={t`Force Quit`}
            cancelLabel={t`Wait`}
            isDestructive
            testID={`${testID}-question`}
            onConfirm={onForceQuit}
            onCancel={onWait}
          />
        </Preview>
      </Layer>
    );
  }

  return (
    <Layer role="button" aria-label={notAnswering(name)} focusable={false} testID={testID} $dark onPress={onPress}>
      <Spinner role="none" $turning={isTurning}><Icon icon={loaderCircle} size={32} stroke={2} /></Spinner>
    </Layer>
  );
};
