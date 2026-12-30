// The surface with a question for a password (T2380, T2530): over all of the display that the compositor names,
// clear around the question, as the compositor dims what is behind. It takes every press there, and has no
// keyboard. Of one that an app asks, only the card takes the pointer: a press beside it gives it no keys.
import type { FC } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Heard } from "./heard.tsx";
import type { AskedQuestion as Question } from "./lockLine.ts";
import { AskedQuestion } from "./askedQuestion.tsx";
import { useDrawnSize } from "./useDrawnSize.ts";

//
// Constants.
//

/** The surface's name, by which the compositor knows it (desktop/compositor/src/lock_program.rs). */
export const QUESTION = "question";

//
// Props.
//

interface QuestionDisplayProps {
  readonly question: Question;
  readonly onDrawn: (surface: string, isDrawn: boolean) => void;
  readonly onSubmit: () => void;
}

//
// Style.
//

const Layout = tiwi.view`
  size-full
`;

//
// Component.
//

export const QuestionDisplay: FC<QuestionDisplayProps> = props => {
  const { question, onDrawn, onSubmit } = props;
  const { box, size } = useDrawnSize(QUESTION, onDrawn);

  return (
    <ShellSurface name={QUESTION} display={question.screen} isDisplayRequired level="aboveAll" keyboard="never" pointer={question.app ? "regions" : undefined}>
      <Layout ref={box} role="none">
        <Heard key={question.number}>
          {size ? <AskedQuestion question={question} onSubmit={onSubmit} /> : undefined}
        </Heard>
      </Layout>
    </ShellSurface>
  );
};
