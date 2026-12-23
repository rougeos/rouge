// The emoji picker (T616; the study and the proposal are kit/docs/proposals/emoji-picker.md): one
// panel, opened at the caret of the field that has the keyboard, with its search field already
// listening. Typing searches at once; the arrows move the selection in the grid while the
// field keeps the keyboard; Return inserts the selected emoji and closes; Escape clears the
// search, then closes. Nothing moves in or out: the panel is whole in its first frame.
//
// In the system it is a surface of the shell's own, above every window, and what it inserts goes
// to the focused field of any app through the compositor (the proposal's "The system shape").
// Here it is an overlay of the canvas's window, and the insert is the root's writer.
import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { native, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { Column } from "@rouge-kit/components";
import { Tr, t, select, useLocale } from "@rouge-kit/intl";
import { CATEGORIES, standIn, withTone, type Emoji, type Tone } from "./emoji.ts";
import { buildIndex, search } from "./search.ts";
import { cellKey, gridOf, move, selectionIn, type CellKey, type Move, type Section, type SectionId } from "./rows.ts";
import { EmojiSearchField } from "./emojiSearchField.tsx";
import { CELL, COLUMNS, EmojiGrid, HEADER, type Density } from "./emojiGrid.tsx";
import { EmojiCategoryBar } from "./emojiCategoryBar.tsx";
import { EmojiFooter, TONE_SAMPLE, type OpenTones } from "./emojiFooter.tsx";
import { useEmojiPicker } from "./useEmojiPicker.ts";

//
// Types.
//

/** How a skin tone is chosen: one default for every emoji, a tone for each emoji, or both (the
 *  default, which an emoji's own choice overrides). */
export type ToneChoice = "default" | "emoji" | "both";

//
// Constants.
//

/** The frequently used emoji shown: two rows. */
const FREQUENT_ROWS = 2;

/** How far under the list's top a category's header lands, its text clear of the fade there. */
const FADE_CLEARANCE = 20;

/** The rows a page key moves. */
const PAGE_ROWS = 6;

//
// Props.
//

interface EmojiPickerProps {
  /** The search it opens with (a picture of a search); none. */
  readonly defaultQuery?: string;
  readonly density: Density;
  readonly toneChoice: ToneChoice;
  readonly categoryPlace: "top" | "bottom";
  /** After an insert: the panel closes, or stays for another. */
  readonly afterInsert: "close" | "stay";
  /** Draws the emoji with the font; otherwise stand-ins (emojiGrid.tsx). */
  readonly shouldDrawGlyphs: boolean;
  /** Its search field takes the keyboard as it appears (not in a canvas picture). */
  readonly shouldAutoFocus?: boolean;
  /** Opens with the tones shown: the selected emoji's, or the default's where there are no
   *  tones for each emoji (a picture of them). */
  readonly isInitiallyShowingTones?: boolean;
  /** The node it opens at (the caret); none to draw it in place. */
  readonly anchor: string | undefined;
  /** Under the caret's line, or above it where the screen has no room below. In the system the
   *  compositor chooses from the screen's edges; a canvas overlay flips only at its window's. */
  readonly side?: "bottom" | "top";
  /** Opened at an anchor, it holds the keyboard until it closes, and a press outside closes it.
   *  Not in a canvas picture, whose driver must still reach the canvas. */
  readonly isModal?: boolean;
  readonly testID: string;
  /** Where the emoji goes: in the system, the focused field. */
  readonly onInsert: (text: string) => void;
  readonly onClose: () => void;
}

//
// Style.
//

const Surface = tiwi(Column)`
  h-[372px]
  rounded-xl
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
  overflow-hidden

  ${{
    density: {
      roomy: `w-[336px]`,
      regular: `w-[340px]`,
      dense: `w-[336px]`,
    },
  }}
`;

const SearchArea = tiwi.view`
  shrink-0
  px-2.5
  pt-2.5
  pb-1.5
`;

const Empty = tiwi(Column)`
  grow
  min-h-0
  items-center
  justify-center
`;

const EmptyText = tiwi.text`
  text-sm
  text-tertiary
`;

//
// Component.
//

export const EmojiPicker: FC<EmojiPickerProps> = props => {
  const { defaultQuery, density, toneChoice, categoryPlace, afterInsert, shouldDrawGlyphs, shouldAutoFocus, isInitiallyShowingTones, anchor, side = "bottom", isModal, testID, onInsert, onClose } = props;
  const { catalog, frequent, uses, defaultTone, tones: chosenTones, insert, setDefaultTone } = useEmojiPicker(onInsert);
  const { direction } = useLocale();
  const [query, setQuery] = useState(defaultQuery ?? "");
  const [selected, setSelected] = useState<CellKey | undefined>(undefined);
  const [openTones, setOpenTones] = useState<OpenTones | undefined>(() => {
    if (!isInitiallyShowingTones) {
      return undefined;
    }
    const first = frequent.find((e) => e.hasTones);
    return toneChoice === "default" || !first
      ? { emoji: TONE_SAMPLE, purpose: "default", tone: defaultTone }
      : { emoji: first, purpose: "insert", tone: chosenTones.get(first.text) ?? (toneChoice === "emoji" ? 0 : defaultTone) };
  });
  const list = useRef<HostNode>(null);
  // Where the list must show once the change that moves it is drawn.
  const toShow = useRef<"start" | { header: string } | { visible: string } | undefined>(undefined);

  const columns = COLUMNS[density];
  const index = useMemo(() => buildIndex(catalog), [catalog]);
  const toneOf = (emoji: Emoji): Tone => {
    if (!emoji.hasTones) {
      return 0;
    }
    const own = toneChoice === "default" ? undefined : chosenTones.get(emoji.text);
    return own ?? (toneChoice === "emoji" ? 0 : defaultTone);
  };
  const sections: Section[] = query.trim() !== ""
    ? [{ id: "results", emoji: search(index, query, uses) }]
    : [
      { id: "recent", emoji: frequent.slice(0, columns * FREQUENT_ROWS) },
      ...CATEGORIES.map((id) => ({ id, emoji: catalog.filter((e) => e.category === id) })),
    ];
  // The selection is a cell; when the grid no longer holds it (a new search), its first cell is.
  const selection = selectionIn(sections, selected);
  const grid = gridOf(sections, columns, selection, {
    title: (id) => t.string`${select(id, {
      recent: "Frequently Used",
      smileys: "Smileys and Feelings",
      people: "People and Gestures",
      nature: "Animals and Nature",
      food: "Food and Drink",
      activities: "Activities",
      travel: "Travel and Places",
      objects: "Objects",
      symbols: "Symbols",
      flags: "Flags",
      other: "",
    })}`,
    glyph: (emoji) => (shouldDrawGlyphs ? withTone(emoji.text, toneOf(emoji)) : standIn(emoji.name, withTone(emoji.text, toneOf(emoji)))),
    label: (emoji) => emoji.name,
  });
  const current = selection !== undefined ? grid.places.get(selection)?.cell : undefined;

  useLayoutEffect(() => {
    const place = toShow.current;
    if (!list.current || !place) {
      return;
    }
    toShow.current = undefined;
    if (typeof place === "object" && "header" in place) {
      // A list can center a row or bring it into view, not put it at its top: from the heights.
      const above = grid.records.slice(0, grid.records.findIndex((r) => r.key === place.header));
      const y = above.reduce((sum, r) => sum + (r.isHeader ? HEADER : CELL[density]), 0);
      native.scrollTo(list.current, 0, Math.max(0, y - FADE_CLEARANCE));
    } else {
      native.show(list.current, place);
    }
  });

  const selectCell = (key: CellKey | undefined) => {
    setSelected(key);
    const record = key !== undefined ? grid.places.get(key)?.record : undefined;
    if (record) {
      toShow.current = { visible: record };
    }
  };
  const insertCell = (emoji: Emoji, tone: Tone, isChosen: boolean) => {
    insert(emoji, withTone(emoji.text, tone), isChosen ? tone : undefined);
    setOpenTones(undefined);
    if (afterInsert === "close") {
      onClose();
    }
  };
  const openTonesOf = (emoji: Emoji) => {
    if (emoji.hasTones && toneChoice !== "default") {
      setOpenTones({ emoji, purpose: "insert", tone: toneOf(emoji) });
    }
  };
  const chooseTone = (tone: Tone) => {
    if (!openTones) {
      return;
    }
    if (openTones.purpose === "default") {
      setDefaultTone(tone);
      setOpenTones(undefined);
    } else {
      insertCell(openTones.emoji, tone, true);
    }
  };

  const onKey = (e: KeyDownEvent) => {
    if (openTones) {
      if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
        const step = (e.key === "ArrowRight") !== (direction === "rtl") ? 1 : -1;
        setOpenTones({ ...openTones, tone: Math.max(0, Math.min(5, openTones.tone + step)) as Tone });
      } else if (e.key === "Enter") {
        chooseTone(openTones.tone);
      } else if (e.key === "Escape") {
        setOpenTones(undefined);
      }
      return;
    }
    if (e.key === "Escape") {
      if (query !== "") {
        setQuery("");
        setSelected(undefined);
        toShow.current = "start";
      } else {
        onClose();
      }
    } else if (e.key === "Enter" && current) {
      if (e.alt) {
        openTonesOf(current.emoji);
      } else {
        insertCell(current.emoji, toneOf(current.emoji), false);
      }
    } else if (e.key !== "Enter") {
      selectCell(move(grid, selection, e.key as Move, PAGE_ROWS, direction === "rtl"));
    }
  };
  const onChangeText = (text: string) => {
    setQuery(text);
    setSelected(undefined);
    setOpenTones(undefined);
    toShow.current = "start";
  };
  const onPressCell = (record: string, column: number, isAlternate: boolean) => {
    const cell = grid.byRecord.get(record)?.[column];
    if (!cell) {
      return;
    }
    setSelected(cell.key);
    if (isAlternate) {
      openTonesOf(cell.emoji);
    } else {
      insertCell(cell.emoji, toneOf(cell.emoji), false);
    }
  };
  const onSelectSection = (section: Exclude<SectionId, "results">) => {
    setQuery("");
    setOpenTones(undefined);
    const first = section === "recent" ? frequent[0] : catalog.find((e) => e.category === section);
    setSelected(first ? cellKey(section, first) : undefined);
    toShow.current = { header: `h:${section}` };
  };

  const bar = (
    <EmojiCategoryBar
      label={t`Categories`}
      sections={frequent.length > 0 ? ["recent", ...CATEGORIES] : CATEGORIES}
      current={current && current.section !== "results" ? current.section : undefined}
      place={categoryPlace}
      testID={`${testID}-categories`}
      onSelect={onSelectSection}
    />
  );

  return (
    <Surface
      overlay={anchor !== undefined ? { anchor, side, align: "start", gap: 6, modal: isModal ?? false } : undefined}
      role="dialog"
      aria-label={t`Emoji`}
      testID={testID}
      $density={density}
      onDismiss={onClose}
    >
      <SearchArea role="none">
        <EmojiSearchField value={query} label={t`Search Emoji`} shouldAutoFocus={shouldAutoFocus} testID={`${testID}-search`} onChangeText={onChangeText} onKey={onKey} />
      </SearchArea>
      {categoryPlace === "top" ? bar : null}
      {grid.records.length > 0 ? (
        <EmojiGrid label={t`Emoji`} records={grid.records} density={density} shouldDrawGlyphs={shouldDrawGlyphs} listRef={list} testID={`${testID}-grid`} onPressCell={onPressCell} />
      ) : (
        <Empty role="status">
          <EmptyText><Tr>No Emoji Found</Tr></EmptyText>
        </Empty>
      )}
      <EmojiFooter
        selected={current ? { emoji: current.emoji, text: withTone(current.emoji.text, toneOf(current.emoji)) } : undefined}
        tones={openTones}
        defaultTone={defaultTone}
        hasDefaultTone={toneChoice !== "emoji"}
        shouldDrawGlyphs={shouldDrawGlyphs}
        testID={`${testID}-foot`}
        onPressTone={chooseTone}
        onOpenDefaultTone={() => setOpenTones({ emoji: TONE_SAMPLE, purpose: "default", tone: defaultTone })}
      />
      {categoryPlace === "bottom" ? bar : null}
    </Surface>
  );
};
