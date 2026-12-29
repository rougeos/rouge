// The question when memory runs out (T2487), a part of the desktop's one program. Its surface is made
// right after the program's first pictures (useMemoryQuestion.ts) with nothing in it, since to make one when
// it is needed would take the memory that is missing; its size never changes, for the same reason. The compositor leaves it out
// of the picture until there is a question, and dims the screen under it then
// (desktop/compositor/docs/memory-line.md).
//
// The compositor shows it, and counts the half second in which no press counts, from when it takes the
// keyboard. So it takes the keyboard once its picture is there: to draw it can take long just then.
import { useEffect, useState, type FC } from "react";
import { t } from "@rouge-kit/intl";
import { ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { MemoryQuestionDialog } from "./memoryQuestionDialog.tsx";
import { useMemoryQuestion } from "./useMemoryQuestion.ts";
import { whenHanded } from "./whenHanded.ts";

//
// Style.
//

// The dialog at its widest and a list of six, with the room of its shadow.
const Ground = tiwi.view`
  w-[672px]
  h-[640px]
`;

//
// Component.
//

export const MemoryQuestion: FC = () => {
  const { isKept, question, isFailed, drawing, drawn, end, resume } = useMemoryQuestion();
  // Only what the compositor saw a person press is an order. The question has the keyboard as it stands.
  const key = t`Go to it with Tab, then press Space.`;
  const isAsking = question !== undefined;
  const [isDrawn, setIsDrawn] = useState(false);
  useEffect(() => {
    setIsDrawn(false);
    return isAsking ? whenHanded(() => setIsDrawn(true)) : undefined;
  }, [isAsking]);
  // A state that the next has overtaken is answered too. Else a program that draws slower than they come
  // would answer none, and the compositor ends one that does not answer.
  const [waits] = useState(() => new Set<() => void>());
  useEffect(() => {
    if (drawing !== undefined) {
      const stop = whenHanded(() => {
        waits.delete(stop);
        drawn(drawing);
      });
      waits.add(stop);
    }
  }, [drawing]);
  useEffect(() => () => waits.forEach(stop => stop()), []);

  return isKept ? (
    <ShellSurface name="memory" level="aboveAll" edge="top" align="center" offset={56} keyboard={isAsking && isDrawn ? "whileShown" : "never"} pointer={isAsking ? "all" : "none"} testID="memory-surface">
      <Ground role="none" assistiveRefusal={{ withKeyboard: key, without: key }}>
        {question ? <MemoryQuestionDialog question={question} isFailed={isFailed} onEnd={end} onResume={resume} /> : undefined}
      </Ground>
    </ShellSurface>
  ) : undefined;
};
