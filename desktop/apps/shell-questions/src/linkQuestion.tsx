// The question whether an app may be linked to a development environment (T2357), on the surface of
// the system's question: by that name the compositor gives it no keyboard by itself, leaves it out
// behind the lock and judges its presses (questionFlow.ts). There is no surface while there is none.
import { useEffect, type FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { ShellSurface } from "@rouge-kit/react";
import { inputBegan } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";
import { LinkCard } from "./linkCard.tsx";
import { useLinkQuestion } from "./useLinkQuestion.ts";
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

export const LinkQuestion: FC = () => {
  const { question, drawing, drawn, choose, link, refuse, close, startAgain, move } = useLinkQuestion();
  useEffect(() => drawing === undefined ? undefined : whenHanded(() => drawn(drawing)), [drawing]);
  const refusal = { withKeyboard: t`Go to it with Tab, then press Space.`, without: t`Control-Command-N goes to it.` };

  return question ? (
    <ShellSurface name="question" level="aboveAll" keyboard="onPress" pointer="regions" testID="question-surface">
      <Said key={`said-${question.number}`} role="status" aria-label={t`A question is waiting. Control-Command-N goes to it.`} />
      <Middle role="none" assistiveRefusal={refusal}>
        <LinkCard key={question.number} question={question} closedDesign="today" onOpen={() => {}} onChoose={environment => choose(environment, inputBegan())} onLink={() => link(inputBegan())} onRefuse={() => refuse(inputBegan())}
          onClose={() => close(inputBegan())} onStartAgain={() => startAgain(inputBegan())} onMove={move} />
      </Middle>
    </ShellSurface>
  ) : null;
};
