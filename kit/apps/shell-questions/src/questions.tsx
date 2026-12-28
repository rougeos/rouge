// The system's question about what an app may do (T1734, D443), a part of the desktop's one program:
// one surface over the windows while there is a question to see, and none else. No app draws it and
// it has no window. The keyboard is its own only where the person's press started the app.
//
// NOT FINAL: the look is with the owner. This is the plainest form of one of the two drawn
// (kit/apps/prototypes/permissions on its design branch), there so that the rules can be checked.
import { useEffect, type FC } from "react";
import { Column } from "@rouge-kit/components";
import { ShellSurface, surfacesHanded } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { QuestionCard } from "./questionCard.tsx";
import { useQuestion } from "./useQuestion.ts";

//
// Style.
//

// The surface is the whole screen, and takes the pointer only on the card.
const Middle = tiwi(Column)`
  size-full
  items-center
  justify-center
`;

//
// Component.
//

export const Questions: FC = () => {
  const { view, drawn, change, answer, refuse, close } = useQuestion();
  const drawing = view?.drawing;
  useEffect(() => {
    if (drawing !== undefined) {
      void surfacesHanded().then(({ isHanded }) => {
        if (isHanded) {
          drawn(drawing);
        }
      });
    }
  }, [drawing]);

  return view ? (
    <ShellSurface name="question" level="aboveAll" keyboard={view.isAsked ? "whileShown" : "onPress"} pointer="regions" testID="question-surface">
      <Middle role="none">
        <QuestionCard key={view.question.number} view={view} onChange={change} onAnswer={answer} onRefuse={refuse} onClose={close} />
      </Middle>
    </ShellSurface>
  ) : null;
};
