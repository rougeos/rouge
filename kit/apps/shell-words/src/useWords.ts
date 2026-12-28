// The words as the compositor tells them, and what is said back: the controller of the list
// (kit/docs/app-structure.md). They are what the person is typing: they go into no log and no file.
import { useEffect, useState } from "react";
import { controller, surfacesHanded } from "@rouge-kit/react";
import { chooseWord, sayWordsDrawn, watchWords, type WordsState } from "@rouge-kit/shell-feed";

//
// Types.
//

export interface WordsController {
  /** There were words since the program started. */
  readonly hasSurface: boolean;
  readonly list: WordsState | undefined;
  readonly pick: (index: number) => void;
}

//
// Controller.
//

export const useWords = controller(function useWords(): WordsController {
  const [list, setList] = useState<WordsState | undefined>(undefined);
  const [hasSurface, setHasSurface] = useState(false);

  useEffect(() => {
    const show = (next: WordsState | undefined) => {
      setList(next);
      setHasSurface((had) => had || next !== undefined);
    };
    const { now, stop } = watchWords(show);
    show(now);
    return stop;
  }, []);

  // Each list, once its picture is with the compositor. One that another has followed is not said.
  useEffect(() => {
    if (!list) return;
    let isCurrent = true;
    void surfacesHanded().then(({ isHanded }) => {
      if (isHanded && isCurrent) {
        sayWordsDrawn(list.number);
      }
    });
    return () => {
      isCurrent = false;
    };
  }, [list]);

  return {
    hasSurface,
    list,
    pick: index => {
      if (list) {
        chooseWord(list.number, index);
      }
    },
  };
});
