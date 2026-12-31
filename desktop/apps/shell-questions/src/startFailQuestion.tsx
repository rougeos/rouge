// The dialog of an app that closed before it showed a window (T2794), on the surface of the system's
// question: by that name the compositor gives it no keyboard by itself, leaves it out behind the lock
// and judges its presses (startFailFlow.ts). There is no surface while there is none.
import { useEffect, type FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { ShellSurface } from "@rouge-kit/react";
import { inputBegan } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";
import { StartFailDialog } from "./startFailDialog.tsx";
import { useStartFailQuestion } from "./useStartFailQuestion.ts";
import { whenHanded } from "./whenHanded.ts";

//
// Style.
//

// The surface is the whole screen, and this the room that the dialog itself has in one (dialog.tsx), so that
// what takes the pointer is where it stands.
const Middle = tiwi(Column)`
  absolute
  inset-x-0
  top-14
  bottom-26
  items-center
  justify-center
`;

// The dialog is drawn over the surface, and says nothing of where presses stop: this box under it
// does, at its width and about its height. Elsewhere they reach what is under the surface.
const Ground = tiwi.view`
  w-96
  h-44
`;

// Seen by nobody: a screen reader says it as it comes. In the overlay layer after the dialog: what
// is under a modal one is told to no screen reader.
const Said = tiwi.view`
  absolute
  w-px
  h-px
`;

//
// Component.
//

export const StartFailQuestion: FC = () => {
  const { question, drawing, drawn, tryAgain, close } = useStartFailQuestion();
  useEffect(() => drawing === undefined ? undefined : whenHanded(() => drawn(drawing)), [drawing]);
  const refusal = { withKeyboard: t`Go to it with Tab, then press Space.`, without: t`Control-Command-N goes to it.` };

  return question ? (
    <ShellSurface name="question" level="aboveAll" keyboard="onPress" pointer="regions" testID="question-surface">
      <Middle role="none" assistiveRefusal={refusal}>
        <Ground role="none" takesPointer />
        <StartFailDialog key={question.number} question={question} onTryAgain={() => tryAgain(inputBegan())} onClose={() => close(inputBegan())} />
        {/* No word of the app's is in this. */}
        <Said key={`said-${question.number}`} overlay={{ at: [0, 0] }} role="status" aria-label={t`An app couldn’t open. Control-Command-N goes to the message.`} />
      </Middle>
    </ShellSurface>
  ) : null;
};
