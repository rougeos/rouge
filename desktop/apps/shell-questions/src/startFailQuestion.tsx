// The dialog of an app that closed before it showed a window (T2794), on the surface of the system's
// question: by that name the compositor gives it no keyboard by itself, leaves it out behind the lock
// and judges its presses (startFailFlow.ts). There is no surface while there is none.
import { useEffect, type FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { ShellSurface } from "@rouge-kit/react";
import { inputBegan } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";
import { StartFailCard } from "./startFailCard.tsx";
import { useStartFailQuestion } from "./useStartFailQuestion.ts";
import { whenHanded } from "./whenHanded.ts";

//
// Style.
//

// The surface is the whole screen, and takes the pointer only on the card.
const Middle = tiwi(Column)`
  size-full
  items-center
  justify-center
`;

// Seen by nobody: a screen reader says it as it comes.
const Said = tiwi.view`
  absolute
  w-px
  h-px
`;

//
// Component.
//

export const StartFailQuestion: FC = () => {
  const { question, drawing, drawn, tryAgain, close, move } = useStartFailQuestion();
  useEffect(() => drawing === undefined ? undefined : whenHanded(() => drawn(drawing)), [drawing]);
  const refusal = { withKeyboard: t`Go to it with Tab, then press Space.`, without: t`Control-Command-N goes to it.` };

  return question ? (
    <ShellSurface name="question" level="aboveAll" keyboard="onPress" pointer="regions" testID="question-surface">
      {/* No word of the app's is in this. */}
      <Said key={`said-${question.number}`} role="status" aria-label={t`An app couldn’t open. Control-Command-N goes to the message.`} />
      <Middle role="none" assistiveRefusal={refusal}>
        <StartFailCard key={question.number} question={question} onTryAgain={() => tryAgain(inputBegan())} onClose={() => close(inputBegan())} onMove={move} />
      </Middle>
    </ShellSurface>
  ) : null;
};
