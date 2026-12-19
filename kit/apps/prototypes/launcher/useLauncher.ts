// The launcher's state and keys (T143), apart from how it is drawn, so that every candidate and
// another surface (the overview of T204) can host the same behavior with a field and a results
// list of their own.
//
// The rule it keeps (the owner, through D175): the list on screen when a key is pressed is the
// list the key acts on. Three things make it so:
// - Every answer is numbered by the query it answers (`seq`). A source that answers late adds its
//   rows only if its number is the current one, and only under the rows already shown (sources
//   come in a fixed order: computed, apps, files), so no row moves and the selected row stays
//   where it is.
// - The selection is a row's id, not an index: a late answer cannot slide another row under it.
// - The keys read the answer and the selection that were last committed to the screen (a ref set
//   in a layout effect), never a newer state that has not been drawn yet; what is opened is named
//   with the answer's number and the row's place in it.
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { KeyDownEvent } from "@rouge-kit/react";
import type { LauncherApp, ResultItem } from "./catalog.ts";
import { appSection, computedSection, fileSection, RECENT, type Section } from "./search.ts";

//
// Types.
//

export interface LauncherAnswer {
  /** The number of the query this answers; it grows by one with every change of the text. */
  readonly seq: number;
  readonly query: string;
  readonly sections: readonly Section[];
  /** Every source has answered: "No Results" may be said. */
  readonly isComplete: boolean;
}

export type OpenAction = "open" | "reveal" | "copy";

export interface Opened {
  readonly item: ResultItem;
  readonly action: OpenAction;
  /** The answer the row came from, and its place in that answer's rows (from 1). */
  readonly seq: number;
  readonly row: number;
}

export type EmptyShows = "nothing" | "recent";

interface State {
  readonly text: string;
  readonly answer: LauncherAnswer;
  readonly selectedId: string | undefined;
}

export interface LauncherOptions {
  /** What the empty field shows. */
  readonly emptyShows: EmptyShows;
  /** The files' answer comes this long after the apps' (0: in the same picture). */
  readonly fileDelayMs: number;
  /** The apps searched; the launcher's catalog unless a host has its own (T219). */
  readonly apps?: readonly LauncherApp[];
  readonly onOpen: (opened: Opened) => void;
  readonly onClose: () => void;
}

export interface Launcher {
  readonly text: string;
  readonly answer: LauncherAnswer;
  readonly selectedId: string | undefined;
  readonly setText: (text: string) => void;
  readonly onKey: (e: KeyDownEvent) => void;
  /** A press on a row: opens it, as Return would. */
  readonly openRow: (id: string) => void;
}

//
// Constants.
//

/** The keys the field gives to the launcher; everything else is the field's editing. A field
 *  claims only the chords it names (docs/commands.md, "Keys"): Command-Return reveals, Command-Down
 *  and Command-Up move by section. */
export const LAUNCHER_KEYS = ["ArrowDown", "ArrowUp", "Enter", "Escape", "Tab", "Mod+Enter", "Mod+ArrowDown", "Mod+ArrowUp"];

//
// Helpers.
//

export const itemsOf = (sections: readonly Section[]): ResultItem[] => sections.flatMap((s) => s.items);

/** The answer for a text, from the sources that answer at once. */
export function answerFor(seq: number, text: string, emptyShows: EmptyShows, fileDelayMs: number, apps?: readonly LauncherApp[]): LauncherAnswer {
  if (text.trim() === "") {
    return { seq, query: text, sections: emptyShows === "recent" ? [RECENT] : [], isComplete: true };
  }
  const now = [computedSection(text), appSection(text, apps)];
  const files = fileDelayMs > 0 ? undefined : fileSection(text);
  return { seq, query: text, sections: [...now, files].filter((s): s is Section => s !== undefined), isComplete: fileDelayMs <= 0 };
}

/** The row that is selected when an answer is first shown: the first, except for the empty field's list. */
const firstOf = (a: LauncherAnswer): string | undefined => (a.query.trim() === "" ? undefined : itemsOf(a.sections)[0]?.id);

//
// Hook.
//

export function useLauncher(options: LauncherOptions): Launcher {
  const { emptyShows, fileDelayMs, apps, onOpen, onClose } = options;
  const [state, setState] = useState<State>(() => {
    const answer = answerFor(0, "", emptyShows, fileDelayMs, apps);
    return { text: "", answer, selectedId: firstOf(answer) };
  });
  // What the screen shows: the keys act on this, not on a newer state.
  const shown = useRef(state);
  useLayoutEffect(() => {
    shown.current = state;
  }, [state]);

  const setText = (text: string) => setState((s) => {
    const answer = answerFor(s.answer.seq + 1, text, emptyShows, fileDelayMs, apps);
    return { text, answer, selectedId: firstOf(answer) };
  });

  // A change of the knobs answers the same text again.
  const isFirst = useRef(true);
  useEffect(() => {
    if (isFirst.current) {
      isFirst.current = false;
      return;
    }
    setText(shown.current.text);
  }, [emptyShows, fileDelayMs]);

  // The late source: its answer joins the current one only if it answers the same query.
  const { seq, query, isComplete } = state.answer;
  useEffect(() => {
    if (isComplete) {
      return undefined;
    }
    const timer = setTimeout(() => {
      const files = fileSection(query);
      setState((s) => {
        if (s.answer.seq !== seq) {
          return s;
        }
        const sections = files ? [...s.answer.sections, files] : s.answer.sections;
        const answer = { ...s.answer, sections, isComplete: true };
        // Rows are only added under the others; a selection is kept, and a list that had no row
        // to select (nothing to open) selects its first.
        return { ...s, answer, selectedId: s.selectedId ?? firstOf(answer) };
      });
    }, fileDelayMs);
    return () => clearTimeout(timer);
  }, [seq, isComplete]);

  const open = (s: State, id: string | undefined, action: OpenAction) => {
    const items = itemsOf(s.answer.sections);
    const index = items.findIndex((i) => i.id === id);
    if (index < 0) {
      return;
    }
    const item = items[index]!;
    const isComputed = item.kind === "calculation" || item.kind === "conversion";
    onOpen({ item, action: isComputed ? "copy" : item.kind === "app" || item.kind === "more" ? "open" : action, seq: s.answer.seq, row: index + 1 });
  };

  const onKey = (e: KeyDownEvent) => {
    const s = shown.current;
    const items = itemsOf(s.answer.sections);
    const at = items.findIndex((i) => i.id === s.selectedId);
    const select = (id: string | undefined) => setState((now) => (now.answer.seq === s.answer.seq ? { ...now, selectedId: id } : now));
    if (e.key === "Escape") {
      if (s.text !== "") {
        setText("");
      } else {
        onClose();
      }
    } else if (e.key === "Enter") {
      open(s, s.selectedId, e.cmd ? "reveal" : "open");
    } else if ((e.key === "ArrowDown" || e.key === "ArrowUp") && !e.cmd) {
      const to = e.key === "ArrowDown" ? (at < 0 ? 0 : Math.min(items.length - 1, at + 1)) : Math.max(0, at - 1);
      select(items[to]?.id);
    } else if (e.key === "Tab" || e.key === "ArrowDown" || e.key === "ArrowUp") {
      // Tab and Command-Down: the next section's first row; Shift-Tab and Command-Up: the previous one's.
      const isBack = e.key === "ArrowUp" || (e.key === "Tab" && e.shift);
      const starts = s.answer.sections.map((sec) => items.indexOf(sec.items[0]!));
      const current = starts.filter((i) => i <= Math.max(at, 0)).length - 1;
      const target = isBack ? (at > starts[current]! ? starts[current] : starts[Math.max(0, current - 1)]) : starts[Math.min(starts.length - 1, current + 1)];
      select(target === undefined ? s.selectedId : items[target]?.id);
    }
  };

  const openRow = (id: string) => open(shown.current, id, "open");

  return { text: state.text, answer: state.answer, selectedId: state.selectedId, setText, onKey, openRow };
}
