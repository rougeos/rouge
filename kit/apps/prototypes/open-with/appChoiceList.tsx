// The chooser's apps, one to choose (T625): the suggested ones under their heading, then the others
// under theirs. Up and Down move the choice, typing goes to a name, two presses open. The library's
// List draws neither an app's picture nor a heading yet; this is what it would have to.
import { useLayoutEffect, useMemo, useRef, type FC } from "react";
import type { Icon as IconData } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { native, TemplateList, when, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { LauncherApp, Tint } from "../app-grid/apps.ts";
import { AppTile } from "./appTile.tsx";

//
// Types.
//

interface Rec {
  readonly key: string;
  readonly kind: "app" | "heading";
  readonly title: string;
  /** At the row's end: that an app is the default, or what a heading's apps can do. */
  readonly note: string;
  readonly icon: IconData | null;
  readonly tint: Tint;
  readonly isChosen: boolean;
}

//
// Constants.
//

const ROW = 36;
const HEADING = 28;
/** Its usual height: the last row, cut, says that there is more. */
const MOST = 268;
/** The heading and a row and a half. With less room than this the dialog scrolls. */
const LEAST = 86;
const TYPED_WITHIN_MS = 1000;
const KEYS = ["ArrowDown", "ArrowUp", "*"];
const TINTS = ["blue", "green", "red", "orange", "yellow", "purple", "pink", "teal", "indigo", "gray"] as const;

const heading = (key: string, title: string, note: string): Rec => ({ key, kind: "heading", title, note, icon: null, tint: "gray", isChosen: false });

//
// Props.
//

interface AppChoiceListProps {
  readonly suggested: readonly LauncherApp[];
  readonly others: readonly LauncherApp[];
  readonly defaultId: string | undefined;
  /** Beside the default's name: whose choice it is. */
  readonly defaultNote: string;
  readonly chosen: string | undefined;
  /** The height there is for it, in points: less than its usual height in a low window. */
  readonly room: number;
  readonly testID: string;
  readonly onChoose: (id: string) => void;
  /** Two presses on an app. */
  readonly onOpen: (id: string) => void;
}

//
// Style.
//

const Frame = tiwi.view`
  flex
  flex-col
  shrink-0
  rounded-xl
  corner-continuous
  overflow-hidden
  border-hairline
  border-line-1
  bg-fill-1
  focus-visible:ring-2
  ring-focus-ring
`;

const Rows = tiwi(TemplateList<Rec>)`
  grow
  min-h-0
  w-full
  py-1
`;

const Item = tiwi.view`
  w-full
`;

const Heading = tiwi.view`
  flex
  flex-row
  items-end
  w-full
  h-7
  px-3
  pb-1
`;

const HeadingTitle = tiwi.text`
  grow
  text-xs
  font-semibold
  text-secondary
`;

const HeadingNote = tiwi.text`
  shrink-0
  text-xs
  text-secondary
`;

const Outer = tiwi.view`
  flex
  flex-row
  w-full
  h-9
  px-1
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  grow
  min-w-0
  px-2
  rounded-lg
  corner-continuous

  ${{
    chosen: `
      bg-fill-3
      inactive:bg-fill-2
    `,
  }}
`;

const Name = tiwi.text`
  grow
  w-0
  min-w-0
  text-sm
  truncate
`;

const Mark = tiwi.text`
  shrink-0
  ms-2
  text-sm
  text-secondary
`;

//
// Component.
//

export const AppChoiceList: FC<AppChoiceListProps> = props => {
  const { suggested, others, defaultId, defaultNote, chosen, room, testID, onChoose, onOpen } = props;
  const list = useRef<HostNode>(null);
  const typed = useRef({ text: "", at: 0 });
  const apps = useMemo(() => [...suggested, ...others], [suggested, others]);
  const rows = useMemo(() => {
    const row = (app: LauncherApp): Rec => ({
      key: app.id, kind: "app", title: app.name, note: app.id === defaultId ? defaultNote : "", icon: app.icon, tint: app.tint, isChosen: app.id === chosen,
    });
    return [
      ...(suggested.length > 0 ? [heading("h:suggested", t.string`Suggested`, ""), ...suggested.map(row)] : []),
      ...(others.length > 0 ? [heading("h:others", t.string`Other Apps`, t.string`Open once only`), ...others.map(row)] : []),
    ];
  }, [suggested, others, defaultId, defaultNote, chosen]);
  const height = rows.reduce((sum, r) => sum + (r.kind === "heading" ? HEADING : ROW), 8);

  useLayoutEffect(() => {
    if (list.current && chosen) {
      native.show(list.current, { visible: chosen });
    }
  }, [chosen]);

  const move = (e: KeyDownEvent) => {
    const at = apps.findIndex(a => a.id === chosen);
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      const next = apps[at < 0 ? 0 : at + (e.key === "ArrowDown" ? 1 : -1)];
      if (next) {
        onChoose(next.id);
      }
      return;
    }
    if (e.key.length !== 1 || e.cmd || e.ctrl) {
      return;
    }
    const now = Date.now();
    const text = (now - typed.current.at < TYPED_WITHIN_MS ? typed.current.text : "") + e.key.toLowerCase();
    typed.current = { text, at: now };
    const named = apps.find(a => a.name.toLowerCase().startsWith(text));
    if (named) {
      onChoose(named.id);
    }
  };

  return (
    <Frame role="listbox" aria-label={t`Apps`} focusable keys={KEYS} style={{ h: Math.min(height, MOST, Math.max(room, LEAST)) }} testID={testID} onKeyDown={move}>
      <Rows
        items={rows}
        keyField="key"
        rowHeight={ROW}
        listRef={list}
        initialScroll={chosen ? { visible: chosen } : undefined}
        testID={`${testID}-rows`}
        row={r => (
          <Item role="none">
            {when(r.kind.eq("heading"), (
              <Heading role="none">
                <HeadingTitle>{r.title}</HeadingTitle>
                <HeadingNote>{r.note}</HeadingNote>
              </Heading>
            ))}
            {when(r.kind.eq("app"), (
              <Outer role="none">
                <Line
                  role="option"
                  aria-label={r.title}
                  aria-selected={r.isChosen}
                  pressSelects
                  focusable={false}
                  $chosen={r.isChosen}
                  testID={`${testID}-${r.key}`}
                  onPress={(e: { count?: number }) => (e.count === 2 ? onOpen : onChoose)(String(r.key))}
                >
                  <AppTile icon={r.icon} tint={r.tint.is(...TINTS)} />
                  <Name>{r.title}</Name>
                  <Mark>{r.note}</Mark>
                </Line>
              </Outer>
            ))}
          </Item>
        )}
      />
    </Frame>
  );
};
