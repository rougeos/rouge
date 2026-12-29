// The words that a typing method offers for what the person is typing (T1922, D263): a part of the
// desktop's one program (desktop/apps/shell). The compositor has the keys, the words and the place
// (desktop/compositor, typing.rs and word_list.rs); this draws them (kit/docs/shell-surfaces.md, "The
// list of words").
//
// For somebody without such a method there is no surface. Once there were words it stays, with nothing in
// it between two of them: the compositor keeps it off the screen, and the next list waits for no new one.
import type { FC } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useWords } from "./useWords.ts";
import { WordList } from "./wordList.tsx";

//
// Style.
//

/** Around the list there is room for its shadow. The compositor places what takes the pointer. */
const Room = tiwi.view`
  flex
  p-5
`;

//
// Component.
//

export const Words: FC = () => {
  const { hasSurface, list, pick } = useWords();

  return hasSurface ? (
    <ShellSurface name="words" level="aboveAll" edge="top" align="start" keyboard="never" pointer="regions">
      <Room role="none">
        {list ? <WordList rows={list.rows} marked={list.marked} text={list.text} hasBefore={list.hasBefore} hasAfter={list.hasAfter} testID="word-list" onPick={pick} /> : null}
      </Room>
    </ShellSurface>
  ) : null;
};
