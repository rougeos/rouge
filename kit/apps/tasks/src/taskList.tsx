// The list of tasks, in groups under headers with their counts: Needs Attention (files that cannot
// be read), In Progress, Queued, Done; or, for the inbox, in no groups. A row: a status mark (a shape, not only a
// colour), a flag on a priority task, the title and how long ago it changed on the first line, the
// owner and the area and the id on the second. One row is selected; Up and Down move the selection over the tasks,
// skipping the headers, and keep it in view. Built on the template list, so the core builds the
// rows and a change to one task splices one record.
//
// Why the app has its own list: the component library's List has no group headers and its row has
// one accessory; Sidebar has headers but one-line rows. The row's look (insets, the 12 pt second
// line) follows list.tsx, and its selection is drawn as the library's lists draw theirs: the look
// they default to (a neutral fill, focused or not) or the one a SelectionLookContext above sets
// (selection-look.ts). A gap for the library: a list with sections and a two-line row with an
// accessory on each line and an icon tinted per row.
import { Column, Row, ROW_INKS, type RowInk, rowInk, selectionFamily, useSelectionLook } from "@rouge-kit/components";
import { native, TemplateList, when, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { circle, circleCheck, circleDot, circlePause, circleQuestionMark, flag, triangleExclamationPoint } from "@rouge-kit/icons";
import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { ago } from "./format.ts";
import { markOf, statusName, type Mark } from "./marks.ts";
import { GROUPS, type ListRow } from "./store.ts";
import { plural, select, t, type Msg, type Text } from "@rouge-kit/intl";

//
// Types.
//

/** Not selected, or selected in the fill, accent or tint look (selection-look.ts). */
type Sel = "rest" | "f" | "a" | "t";

interface Rec {
  key: string;
  kind: "task" | "header" | "first";
  isHeader: boolean;
  isTask: boolean;
  isFirst: boolean;
  heading: string;
  count: string;
  title: string;
  meta: string;
  tid: string;
  when: string;
  glyph: IconData;
  mark: Mark;
  tint: Mark | "on";
  label: string;
  isSelected: boolean;
  sel: Sel;
  /** The ink of the second line and the ends on a selected row (selection-look.ts). */
  ink: RowInk;
  /** Waiting on the owner: the row's question mark carries an id the checks find in drawn frames. */
  isWaiting: boolean;
  /** On the critical path: the flag before the title. */
  isPriority: boolean;
}

//
// Constants.
//

const MARKS: Record<Mark, IconData> = {
  queued: circle,
  "in-progress": circleDot,
  done: circleCheck,
  blocked: circlePause,
  waiting: circleQuestionMark,
  broken: triangleExclamationPoint,
};
/** The list's groups. */
const GROUP_NAMES: Record<(typeof GROUPS)[number], Msg> = {
  broken: t`Needs Attention`,
  "in-progress": t`In Progress`,
  queued: t`Queued`,
  done: t`Done`,
};
const TINTS = ["queued", "in-progress", "done", "blocked", "waiting", "broken", "on"] as const;
const SELS = ["rest", "f", "a", "t"] as const;

/** A task row's height, and a header's (the first header has no room above it). */
const ROW_HEIGHT = 44;

const MARK_ICON = { w: 14, h: 14, shrink: 0 } as const;
const FLAG_ICON = { w: 11, h: 11, shrink: 0 } as const;

//
// Props.
//

interface TaskListProps {
  readonly rows: readonly ListRow[];
  /** The selected file. */
  readonly selected: string | null;
  readonly now: Date;
  readonly offset: number;
  readonly emptyText: Text;
  /** Under group headers (the default), or in one run with none (the inbox). */
  readonly isGrouped?: boolean;
  readonly testID: string;
  readonly onSelect: (file: string) => void;
}

//
// Style.
//

const Rows = tiwi(Column)`
  min-h-0
  grow
  focus-visible:ring-2
  ring-focus-ring
  ring-inset
`;

const Body = tiwi(Column)`
  grow
  min-h-0
  w-full
`;

const Empty = tiwi.view`
  grow
  items-center
  justify-center
  px-4
`;

const EmptyText = tiwi.text`
  text-secondary
`;

// The first header's row is 28 pt, as a sidebar row, and its heading fills it (its text sits at
// the bottom, pb-1), so the heading's top is the row's top: the sidebar's first row is level
// with it (T150).
const Slot = tiwi.view`
  w-full
  px-2.5

  ${{
    kind: {
      task: "h-11",
      header: `
        h-9
        pt-3
      `,
      first: "h-7",
    },
  }}
`;

const Header = tiwi(Row)`
  items-end
  w-full
  h-full
  px-1.5
  pb-1
  gap-1.5
`;

const HeaderText = tiwi.text`
  text-xs
  font-semibold
  text-secondary
  truncate
  min-w-0
`;

const HeaderCount = tiwi.text`
  text-xs
  text-secondary
`;

const Line = tiwi(Row)`
  items-center
  w-full
  h-full
  px-1.5
  gap-2
  rounded-md
  corner-continuous
  text-primary

  ${{
    sel: {
      rest: "",
      f: `
        bg-fill-3
        inactive:bg-fill-2
      `,
      a: `
        bg-accent
        text-accent-ink
        inactive:bg-fill-2
        inactive:text-primary
      `,
      t: `
        bg-accent-tint
        inactive:bg-fill-2
      `,
    },
  }}
`;

// The mark's ink: its status's, or the accent's ink while the row is selected in the accent look.
const MarkCell = tiwi.view`
  w-4
  h-full
  shrink-0
  items-center
  justify-center

  ${{
    tint: {
      queued: "text-secondary",
      "in-progress": "text-accent",
      done: "text-positive",
      blocked: "text-warning",
      waiting: "text-warning",
      broken: "text-danger",
      on: `
        text-accent-ink
        inactive:text-secondary
      `,
    },
  }}
`;

const Texts = tiwi(Column)`
  w-0
  grow
  justify-center
`;

const TextLine = tiwi(Row)`
  items-center
  w-full
`;

const Title = tiwi.text`
  grow
  w-0
  min-w-0
  truncate
  text-[13px]
  leading-[16px]
`;

const Second = tiwi.text`
  grow
  w-0
  min-w-0
  truncate
  text-secondary
  text-[12px]
  leading-[15px]

  ${{
    ink: {
      none: "",
      contrast: `
        text-accent-ink
        inactive:text-secondary
      `,
      primary: `
        text-primary
        inactive:text-secondary
      `,
    },
  }}
`;

const End = tiwi.text`
  shrink-0
  ms-2
  text-secondary
  text-[12px]
  leading-[15px]

  ${{
    ink: {
      none: "",
      contrast: `
        text-accent-ink
        inactive:text-secondary
      `,
      primary: `
        text-primary
        inactive:text-secondary
      `,
    },
  }}
`;

// A priority task's flag, before its title, in the ink of the row's ends.
const Flag = tiwi.view`
  shrink-0
  me-1
  text-secondary

  ${{
    ink: {
      none: "",
      contrast: `
        text-accent-ink
        inactive:text-secondary
      `,
      primary: `
        text-primary
        inactive:text-secondary
      `,
    },
  }}
`;

// Rows 3 pt in from the list's ends, as the component library's List: its scroll bar follows that
// content inset, so its knob at rest is level with the first row. A drag stretches it and springs
// it back even when its rows fit, as the sidebar beside it.
const List = tiwi(TemplateList<Rec>)`
  grow
  min-h-0
  w-full
  py-[3px]
  bounce-always-y
`;

// Over a waiting task's question mark: an id the checks find in drawn frames.
const WaitingMark = tiwi.view`
  absolute
  inset-0
`;

//
// Component.
//

export const TaskList: FC<TaskListProps> = props => {
  const { rows, selected, now, offset, emptyText, isGrouped = true, testID, onSelect } = props;
  const [isFocused, setFocused] = useState(false);
  const look = useSelectionLook("fill", "list");
  const family = selectionFamily(look, isFocused);
  const listRef = useRef<HostNode>(null);
  const wrapRef = useRef<HostNode>(null);
  const order = useMemo(() => rows.map((r) => r.file), [rows]);

  const records = useMemo<Rec[]>(() => {
    const out: Rec[] = [];
    const counts = new Map<number, number>();
    for (const r of rows) counts.set(r.grp, (counts.get(r.grp) ?? 0) + 1);
    let grp = -1;
    for (const r of rows) {
      if (isGrouped && r.grp !== grp) {
        grp = r.grp;
        // Rows are data the core draws: their text is made now (formatting in the core is stage 5).
        const name = String(GROUP_NAMES[GROUPS[grp] ?? "done"]);
        const n = counts.get(grp) ?? 0;
        out.push({
          key: `group:${GROUPS[grp]}`, kind: out.length === 0 ? "first" : "header", isHeader: true, isTask: false, isFirst: out.length === 0, heading: name, count: String(n),
          title: "", meta: "", tid: "", when: "", glyph: circle, mark: "queued", tint: "queued", label: t.string`${name}, ${plural(n, { one: "# task", other: "# tasks" })}`, isSelected: false, sel: "rest", ink: "none", isWaiting: false, isPriority: false,
        });
      }
      const mark = markOf(r);
      const isOn = r.file === selected;
      const sel: Sel = isOn ? family : "rest";
      const ink: RowInk = isOn ? rowInk(family) : "none";
      const tint = ink === "contrast" ? "on" : mark;
      if (r.error != null) {
        out.push({
          key: r.file, kind: "task", isHeader: false, isTask: true, isFirst: false, heading: "", count: "", title: r.file, meta: r.error, tid: "", when: "",
          glyph: MARKS.broken, mark, tint, label: t.string`${r.file}, cannot be read`, isSelected: isOn, sel, ink, isWaiting: false, isPriority: false,
        });
        continue;
      }
      const when = r.updated_at != null ? ago(r.updated_at, now, offset) : "";
      const status = String(statusName(r.status));
      const iteration = r.look != null && r.waiting ? t.string`Iteration ${r.look} to look at` : undefined;
      const title = r.title ?? "";
      const tid = r.tid ?? "";
      const owner = r.owner ?? "";
      const area = r.area_name ?? r.area ?? "";
      const rank = r.priority ? "high" : "normal";
      out.push({
        // A design round with an iteration waiting for the owner's eyes says so first.
        key: r.file, kind: "task", isHeader: false, isTask: true, isFirst: false, heading: "", count: "", title: r.title ?? "",
        meta: [iteration, r.owner, r.area_name ?? r.area].filter(Boolean).join(" · "),
        tid: r.tid ?? "", when, glyph: MARKS[mark], mark, tint,
        // The row's accessible name: the title, then the facts the row draws.
        label: t.string`${title}${select(rank, { high: ", priority", other: "" })}, ${tid}, ${status}${select(mark, { waiting: ", waiting on you", blocked: ", blocked", other: "" })}, ${owner}, ${area}, ${when}`
          + (iteration ? `, ${iteration}` : ""),
        isSelected: isOn, sel, ink, isWaiting: mark === "waiting", isPriority: r.priority === 1,
      });
    }
    return out;
  }, [rows, selected, family, now, offset, isGrouped]);

  // The keyboard moves over the tasks only; the row reached is kept in view in the frame that
  // draws the move.
  const keep = useRef<string | null>(null);
  useLayoutEffect(() => {
    const k = keep.current;
    keep.current = null;
    if (k != null && listRef.current) native.show(listRef.current, { visible: k });
  });
  const live = useRef({ order, selected, onSelect });
  live.current = { order, selected, onSelect };
  const move = (to: string | undefined) => {
    if (to == null) return;
    keep.current = to;
    live.current.onSelect(to);
  };
  const onKey = (e: KeyDownEvent) => {
    const { order: o, selected: s } = live.current;
    if (!o.length) return;
    const i = s != null ? o.indexOf(s) : -1;
    switch (e.key) {
      case "ArrowDown": return move(o[i < 0 ? 0 : Math.min(o.length - 1, i + 1)]);
      case "ArrowUp": return move(o[i < 0 ? 0 : Math.max(0, i - 1)]);
      case "Home": return move(o[0]);
      case "End": return move(o[o.length - 1]);
    }
  };
  const press = (k: string) => {
    if (!live.current.order.includes(k)) return;
    live.current.onSelect(k);
    if (wrapRef.current) native.focus(wrapRef.current);
  };
  const pressRef = useRef(press);
  pressRef.current = press;

  return (
    <Rows
      ref={wrapRef}
      role="listbox"
      aria-label={t`Tasks`}
      testID={testID}
      focusable
      keys={["ArrowDown", "ArrowUp", "Home", "End"]}
      onKeyDown={onKey}
      onFocus={() => setFocused(true)}
      onBlur={() => setFocused(false)}
    >
      <Body role="none">
        {rows.length === 0 ? (
          <Empty role="none"><EmptyText testID={`${testID}-empty`}>{emptyText}</EmptyText></Empty>
        ) : (
          <List
            items={records}
            keyField="key"
            rowHeight={ROW_HEIGHT}
            listRef={listRef}
            testID={`${testID}-list`}
            row={(r) => (
              <Slot role="none" $kind={r.kind.is("task", "header", "first")}>
                {when(r.isHeader, (
                  <Header role="heading" aria-label={r.label} testID={`${testID}-${r.key}`}>
                    <HeaderText>{r.heading}</HeaderText>
                    <HeaderCount>{r.count}</HeaderCount>
                  </Header>
                ))}
                {when(r.isTask, (
                  <Line
                    $sel={r.sel.is(...SELS)}
                    role="option"
                    testID={`${testID}-${r.key}`}
                    aria-label={r.label}
                    aria-selected={r.isSelected}
                    focusable={false}
                    onPress={() => pressRef.current(String(r.key))}
                  >
                    <MarkCell role="none" $tint={r.tint.is(...TINTS)}>
                      <icon glyph={r.glyph} stroke={2} style={MARK_ICON} />
                      {when(r.isWaiting, <WaitingMark role="none" testID={`${testID}-${r.key}-waiting`} />)}
                    </MarkCell>
                    <Texts role="none">
                      <TextLine role="none">
                        {when(r.isPriority, (
                          <Flag role="none" $ink={r.ink.is(...ROW_INKS)} testID={`${testID}-${r.key}-priority`}>
                            <icon glyph={flag} stroke={2} style={FLAG_ICON} />
                          </Flag>
                        ))}
                        <Title>{r.title}</Title>
                        <End $ink={r.ink.is(...ROW_INKS)}>{r.when}</End>
                      </TextLine>
                      <TextLine role="none">
                        <Second $ink={r.ink.is(...ROW_INKS)}>{r.meta}</Second>
                        <End $ink={r.ink.is(...ROW_INKS)}>{r.tid}</End>
                      </TextLine>
                    </Texts>
                  </Line>
                ))}
              </Slot>
            )}
          />
        )}
      </Body>
    </Rows>
  );
};
