// The system's question about what an app may do (T1734, D443), a part of the desktop's one program:
// one surface over the windows while there is a question to see, and none else. No app draws it and
// it has no window. The keyboard is its own only where the person's press started the app.
// A start's question is a card in the middle; one thing asked alone is a notice in the corner.
import { useEffect, type FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { ShellSurface } from "@rouge-kit/react";
import { inputBegan } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";
import { DiskQuestion } from "./diskQuestion.tsx";
import { LinkCard } from "./linkCard.tsx";
import { LinkQuestion } from "./linkQuestion.tsx";
import { QuestionCard } from "./questionCard.tsx";
import { QuestionNotice } from "./questionNotice.tsx";
import { StartFailQuestion } from "./startFailQuestion.tsx";
import { StuckQuestion } from "./stuckQuestion.tsx";
import { useQuestion } from "./useQuestion.ts";
import { WebLinkQuestion } from "./webLinkQuestion.tsx";
import { whenHanded } from "./whenHanded.ts";

//
// Style.
//

// The surface is the whole screen, and takes the pointer only on the card or the notice.
const Middle = tiwi(Column)`
  size-full
  items-center
  justify-center
`;

// Under the menu bar, at the far end: where notifications come.
const Corner = tiwi(Column)`
  size-full
  items-end
  pt-10
  pe-3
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

export const Questions: FC = () => {
  const { view, linkQuestion, drawn, change, choose, showSettings, answer, refuse, close, move } = useQuestion();
  const drawing = view?.drawing;
  useEffect(() => drawing === undefined ? undefined : whenHanded(() => drawn(drawing)), [drawing]);

  // Only what the compositor saw a person press is an answer (questionFlow.ts). A question that nobody
  // asked for, and a notice, have the keyboard once the key has led to them.
  const refusal = { withKeyboard: t`Go to it with Tab, then press Space.`, without: t`Control-Command-N goes to it.` };

  // One question at a time: a disk's waits until this one is answered, one about a web page's link until both
  // are, one about an environment until all three are, and an app that did not open is said when none stands.
  return view ? (
    <ShellSurface name="question" level="aboveAll" keyboard={view.isAsked ? "whileShown" : "onPress"} pointer="regions" testID="question-surface">
      {/* One that has the keyboard is read as it takes it. No word of the app's is in this. */}
      {view.isSaid ? <Said key={`said-${view.question.number}`} role="status" aria-label={t`A question is waiting. Control-Command-N goes to it.`} /> : undefined}
      {view.question.kind === "alone" ? (
        <Corner role="none" assistiveRefusal={refusal}>
          <QuestionNotice key={view.question.number} view={view} onAnswer={() => answer(inputBegan())} onRefuse={() => refuse(inputBegan())} onClose={() => close(inputBegan())} />
        </Corner>
      ) : linkQuestion ? (
        <Middle role="none" assistiveRefusal={refusal}>
          <LinkCard key={linkQuestion.number} question={linkQuestion} onChoose={environment => choose(environment, inputBegan())} onLink={() => answer(inputBegan())} onRefuse={() => refuse(inputBegan())}
            onClose={() => close(inputBegan())} onStartAgain={() => {}} onOpenSettings={() => showSettings(inputBegan())} onMove={move} />
        </Middle>
      ) : (
        <Middle role="none" assistiveRefusal={refusal}>
          <QuestionCard key={view.question.number} view={view} onChange={(word, isAllowed) => change(word, isAllowed, inputBegan())} onAnswer={() => answer(inputBegan())} onRefuse={() => refuse(inputBegan())}
            onClose={() => close(inputBegan())} onMove={move} />
        </Middle>
      )}
    </ShellSurface>
  ) : (
    <>
      <DiskQuestion />
      <WebLinkQuestion />
      <LinkQuestion />
      <StartFailQuestion />
      <StuckQuestion />
    </>
  );
};
