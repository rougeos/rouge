// The question whether a web page's link may open an app (@rouge-kit/open-with), on the surface of the
// system's question: by that name the compositor gives it no keyboard by itself unless the person asked,
// leaves it out behind the lock and judges its presses (webLinkFlow.ts). There is no surface while there
// is none, and while it is there it takes the whole screen, so that nothing is pressed beside it.
// The desktop's one Open With dialog is given what is asked and gives back the chosen app, or a no: all
// that is a rule of this question is in the flow (webLinkFlow.ts).
import { useEffect, type FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { ShellSurface } from "@rouge-kit/react";
import { inputBegan } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";
import { OpenWithDialog } from "@rouge-kit/open-with/dialog";
import { useWebLinkQuestion } from "./useWebLinkQuestion.ts";
import { whenHanded } from "./whenHanded.ts";

//
// Style.
//

// It dims what is under it, as the canvas shows the dialog: the compositor dims nothing for a question.
const Whole = tiwi(Column)`
  size-full
  bg-scrim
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

export const WebLinkQuestion: FC = () => {
  const { question, drawing, drawn, open, cancel } = useWebLinkQuestion();
  useEffect(() => drawing === undefined ? undefined : whenHanded(() => drawn(drawing)), [drawing]);
  const refusal = { withKeyboard: t`Go to it with Tab, then press Space.`, without: t`Control-Command-N goes to it.` };

  return question ? (
    <ShellSurface name="question" level="aboveAll" keyboard={question.isAsked ? "whileShown" : "onPress"} testID="question-surface">
      {question.isSaid ? <Said key={`said-${question.number}`} role="status" aria-label={t`A question is waiting. Control-Command-N goes to it.`} /> : undefined}
      <Whole role="none" assistiveRefusal={refusal}>
        <OpenWithDialog key={question.number} asked={question.asked}
          onOpen={id => open(question.asked.apps.findIndex(app => app.id === id), inputBegan())} onCancel={() => cancel(inputBegan())} />
      </Whole>
    </ShellSurface>
  ) : null;
};
