// The question when memory runs out (T2487), a part of the desktop's one program. Its surface is there
// from the program's start with nothing in it, since to make one at that moment would need the
// memory that is missing; its size never changes, for the same reason. The compositor leaves it out
// of the picture until there is a question, and dims the screen under it then
// (desktop/compositor/docs/memory-line.md).
import type { FC } from "react";
import { t } from "@rouge-kit/intl";
import { ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { MemoryQuestionDialog } from "./memoryQuestionDialog.tsx";
import { useMemoryQuestion } from "./useMemoryQuestion.ts";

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
  const { question, isFailed, end, resume } = useMemoryQuestion();
  // Only what the compositor saw a person press is an order. The question has the keyboard as it stands.
  const key = t`Go to it with Tab, then press Space.`;

  return (
    <ShellSurface name="memory" level="aboveAll" edge="top" align="center" offset={56} keyboard={question ? "whileShown" : "never"} pointer={question ? "all" : "none"} testID="memory-surface">
      <Ground role="none" assistiveRefusal={{ withKeyboard: key, without: key }}>
        {question ? <MemoryQuestionDialog question={question} isFailed={isFailed} onEnd={end} onResume={resume} /> : undefined}
      </Ground>
    </ShellSurface>
  );
};
