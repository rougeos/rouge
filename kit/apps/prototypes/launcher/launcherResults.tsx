// The launcher's results (T143): the sections of an answer as one list, its selected row in the
// accent, written so that any surface can host it with a field of its own (the candidates here,
// the overview of T204). It holds no state: the answer and the selected row come in, a press on a
// row goes out. The focus stays in the field; the list never takes it.
//
// It is a template list (docs/lists.md): the row is written once and the core builds rows from
// records, so a keystroke sends only the records that changed. A result is one object for the
// whole session (catalog.ts), and its record is kept while the row and its selection are the
// same, so rows that stay from one keystroke to the next cost nothing. The design is fixed for
// the life of the list (the template is made at its first render): a host that switches designs
// gives the list a new key.
//
// Ours, to judge in the canvas: rows of 32 pt (A), 24 (B) and 44 (C, two lines); section titles
// of 28 pt in A and C, a 92 pt column of section names in B as the classic menu had; app tiles
// 22, 16 and 30 pt in the dock's colors; the selection in the accent. Nothing changes under the
// pointer: the keyboard's selection is the one thing that moves (launcher.md, "Hover").
import { useLayoutEffect, useMemo, useRef, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { native, TemplateList, when, type HostNode } from "@rouge-kit/react";
import { Column, Row } from "@rouge-kit/components";
import { HUES, type Hue, type ResultItem } from "./catalog.ts";
import type { Section } from "./search.ts";

//
// Types.
//

/** A: a panel in the middle; B: a menu from the bar's search item; C: a bar under the menu bar. */
export type LauncherDesign = "center" | "menu" | "top";

// A row's record, as the template reads it. An absent icon is `null`: the core reads a missing
// field as unset.
interface Rec {
  key: string;
  isHeader: boolean;
  isItem: boolean;
  title: string;
  /** The accessible name: the title, and the detail when it says more ("413, 12 × 34 + 5"). */
  name: string;
  detail: string;
  hasDetail: boolean;
  /** B's section name, on a section's first row only. */
  label: string;
  glyph: IconData | null;
  hasTile: boolean;
  hasGlyph: boolean;
  hue: Hue;
  isSelected: boolean;
}

//
// Constants.
//

/** Each design's row, section title and most height, in points. */
export const METRICS: Record<LauncherDesign, { readonly row: number; readonly header: number; readonly max: number }> = {
  center: { row: 32, header: 28, max: 352 },
  menu: { row: 24, header: 0, max: 376 },
  top: { row: 44, header: 28, max: 392 },
};

/** The list's inset above its first row and below its last. */
const INSET = 6;

const GLYPH: Record<LauncherDesign, { readonly tile: number; readonly glyph: number }> = {
  center: { tile: 14, glyph: 16 },
  menu: { tile: 11, glyph: 16 },
  top: { tile: 18, glyph: 20 },
};

//
// Props.
//

interface LauncherResultsProps {
  readonly design: LauncherDesign;
  readonly label: string;
  /** The answer's number: when it changes, the list shows its start. */
  readonly seq: number;
  readonly sections: readonly Section[];
  readonly selectedId: string | undefined;
  /** A fixed height, the list scrolling past it; otherwise the design's (T219: the combined
   *  launcher's results fill the room of its grid, so that the panel does not change size). */
  readonly height?: number;
  readonly testID: string;
  readonly onPress: (id: string) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  shrink-0
`;

const Rows = tiwi(TemplateList<Rec>)`
  w-full
  h-full
  py-1.5
`;

const Slot = tiwi.view`
  w-full
`;

const RowFrame = tiwi(Row)`
  w-full
  px-1.5
`;

const Header = tiwi(Row)`
  w-full
  h-7
  items-end
  pb-1
  px-4
`;

const HeaderText = tiwi.text`
  text-xs
  font-semibold
  text-secondary
  truncate
`;

const SectionLabel = tiwi.text`
  w-[92px]
  shrink-0
  pe-3
  text-xs
  text-end
  text-secondary
  truncate
  leading-6
`;

const Item = tiwi(Row)`
  grow
  min-w-0
  items-center
  rounded-md
  corner-continuous
  text-primary

  ${{
    design: {
      center: `
        h-8
        gap-2.5
        px-2.5
      `,
      menu: `
        h-6
        gap-2
        px-2
        rounded-sm
      `,
      top: `
        h-11
        gap-3
        px-2.5
        rounded-lg
      `,
    },
    selected: `
      bg-accent
      text-accent-ink
    `,
  }}
`;

const Tile = tiwi.view`
  shrink-0
  items-center
  justify-center
  corner-continuous
  text-white

  ${{
    design: {
      center: `
        size-[22px]
        rounded-md
      `,
      menu: `
        size-4
        rounded-sm
      `,
      top: `
        size-[30px]
        rounded-lg
      `,
    },
    hue: {
      blue: "bg-[#3b82c4]",
      green: "bg-[#3faa5a]",
      red: "bg-[#d4513f]",
      orange: "bg-[#e08a2c]",
      violet: "bg-[#7c5cc4]",
      teal: "bg-[#2f9e9a]",
      gray: "bg-[#6b7280]",
      pink: "bg-[#d0508a]",
    },
  }}
`;

const GlyphCell = tiwi.view`
  shrink-0
  items-center
  justify-center
  text-secondary

  ${{
    design: {
      center: "size-[22px]",
      menu: "size-4",
      top: "size-[30px]",
    },
    selected: "text-accent-ink",
  }}
`;

const Glyph = tiwi.icon`
  shrink-0
`;

const Texts = tiwi(Row)`
  grow
  w-0
  min-w-0

  ${{
    design: {
      center: `
        items-center
        gap-3
      `,
      menu: `
        items-center
        gap-3
      `,
      top: `
        flex-col
        justify-center
      `,
    },
  }}
`;

const Title = tiwi.text`
  min-w-0
  shrink
  truncate

  ${{
    design: {
      center: "text-sm",
      menu: "text-xs",
      top: "text-sm",
    },
  }}
`;

// A and B: at the row's end, shrinking first; C: the second line.
const Detail = tiwi.text`
  min-w-0
  truncate
  text-xs
  text-secondary

  ${{
    design: {
      center: `
        grow
        w-0
        text-end
      `,
      menu: `
        grow
        w-0
        text-end
      `,
      top: "w-full",
    },
    selected: "text-accent-ink",
  }}
`;

//
// Component.
//

export const LauncherResults: FC<LauncherResultsProps> = props => {
  const { design, label, seq, sections, selectedId, height, testID, onPress } = props;
  const m = METRICS[design];
  // The template's press handler is made once: it calls the newest handler through this.
  const press = useRef(onPress);
  press.current = onPress;
  const listRef = useRef<HostNode>(null);

  const cache = useRef(new Map<string, { item: ResultItem | undefined; sig: string; rec: Rec }>());
  const records = useMemo<Rec[]>(() => {
    const next = new Map<string, { item: ResultItem | undefined; sig: string; rec: Rec }>();
    const keep = (key: string, item: ResultItem | undefined, sig: string, make: () => Rec): Rec => {
      const old = cache.current.get(key);
      const entry = old && old.item === item && old.sig === sig ? old : { item, sig, rec: make() };
      next.set(key, entry);
      return entry.rec;
    };
    const out = sections.flatMap((s) => [
      ...(m.header > 0 ? [keep(`h-${s.id}`, undefined, s.title, () => ({
        key: `h-${s.id}`, isHeader: true, isItem: false, title: s.title, name: s.title, detail: "", hasDetail: false, label: "",
        glyph: null, hasTile: false, hasGlyph: false, hue: "gray", isSelected: false,
      }))] : []),
      ...s.items.map((it, i) => {
        const isSelected = it.id === selectedId;
        const sectionLabel = design === "menu" && i === 0 ? s.title : "";
        return keep(it.id, it, `${isSelected ? "s" : ""}${sectionLabel}`, () => ({
          key: it.id, isHeader: false, isItem: true, title: it.title,
          name: it.kind === "calculation" || it.kind === "conversion" ? `${it.title}, ${it.detail}` : it.title,
          detail: it.kind === "app" && design !== "top" ? "" : it.detail, hasDetail: it.kind === "app" ? design === "top" : it.detail !== "",
          label: sectionLabel, glyph: it.icon, hasTile: it.hue !== undefined, hasGlyph: it.hue === undefined, hue: it.hue ?? "gray", isSelected,
        }));
      }),
    ]);
    cache.current = next;
    return out;
  }, [sections, selectedId, design]);

  // The list's height follows its rows, up to the design's most; past it the list scrolls.
  const rows = sections.reduce((n, s) => n + s.items.length, 0);
  const content = INSET * 2 + rows * m.row + (m.header > 0 ? sections.length * m.header : 0);
  const h = height ?? (design === "center" ? m.max : Math.min(m.max, content));

  // A new answer shows its start; a moved selection is brought into view by the smallest move.
  const sent = useRef({ seq, selectedId });
  useLayoutEffect(() => {
    const list = listRef.current;
    const was = sent.current;
    sent.current = { seq, selectedId };
    if (!list) {
      return;
    }
    if (was.seq !== seq) {
      native.show(list, "start");
    } else if (selectedId !== undefined && selectedId !== was.selectedId) {
      native.show(list, { visible: selectedId });
    }
  }, [seq, selectedId]);

  return (
    <Layout role="listbox" aria-label={label} testID={testID} style={{ h }}>
      <Rows
        items={records}
        keyField="key"
        rowHeight={m.row}
        listRef={listRef}
        testID={`${testID}-list`}
        row={(r) => (
          <Slot role="none">
            {when(r.isHeader, <Header role="none"><HeaderText role="none">{r.title}</HeaderText></Header>)}
            {when(r.isItem, (
              <RowFrame role="none">
                {design === "menu" ? <SectionLabel role="none">{r.label}</SectionLabel> : null}
                <Item
                  role="option"
                  testID={`${testID}-${r.key}`}
                  aria-label={r.name}
                  aria-selected={r.isSelected}
                  focusable={false}
                  $design={design}
                  $selected={r.isSelected}
                  onPress={() => press.current(String(r.key))}
                >
                  {when(r.hasTile, (
                    <Tile role="none" $design={design} $hue={r.hue.is(...HUES)}>
                      <Glyph glyph={r.glyph} stroke={2} style={{ w: GLYPH[design].tile, h: GLYPH[design].tile }} />
                    </Tile>
                  ))}
                  {when(r.hasGlyph, (
                    <GlyphCell role="none" $design={design} $selected={r.isSelected}>
                      <Glyph glyph={r.glyph} stroke={1.75} style={{ w: GLYPH[design].glyph, h: GLYPH[design].glyph }} />
                    </GlyphCell>
                  ))}
                  <Texts role="none" $design={design}>
                    <Title role="none" $design={design}>{r.title}</Title>
                    {when(r.hasDetail, <Detail role="none" $design={design} $selected={r.isSelected}>{r.detail}</Detail>)}
                  </Texts>
                </Item>
              </RowFrame>
            ))}
          </Slot>
        )}
      />
    </Layout>
  );
};
