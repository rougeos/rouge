// The apps of the Open With dialog, one to choose (openWithDialog.tsx): a file's suggested ones under
// their heading and the others under theirs, or the apps that declare a kind of link. Up and Down move
// the choice, typing goes to a name, two presses on a file's app open it. It is a template list, so that
// with 150 apps only the rows near the view are built.
import { useLayoutEffect, useMemo, useRef, type FC } from "react";
import { iconShape, useAppIcons } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { native, TemplateList, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { OpenWithApp, OpenWithAsked, OpenWithLinkApp } from "./openWith.ts";
import { ICON, OpenWithRow, type OpenWithRec } from "./openWithRow.tsx";
import { asker, plain } from "./plainText.ts";

//
// Constants.
//

const ROW = 36;
const HEADING = 28;
/** Above the first row and below the last. */
const EDGE = 4;
const MOST = 268;
const TYPED_WITHIN_MS = 1000;
const KEYS = ["ArrowDown", "ArrowUp", "*"];

/** The list's height: all of it, or as many rows as fit with the last cut in half, which says that
 *  there is more. */
const heightFor = (rows: readonly OpenWithRec[]) => {
  let top = EDGE;
  let cut = top;
  for (const row of rows) {
    if (row.isApp && top + ROW / 2 <= MOST) {
      cut = top + ROW / 2;
    }
    top += row.isHeading ? HEADING : ROW;
  }
  return top + EDGE <= MOST ? top + EDGE : cut;
};

const heading = (key: string, title: string, note: string): OpenWithRec => ({
  key, isApp: false, isHeading: true, title, isTitleId: false, note, isNoteId: false,
  spoken: "", isChosen: false, isDisabled: false,
  hasPlate: false, square: undefined, cut: undefined, whole: undefined,
});

//
// Props.
//

interface OpenWithListProps {
  readonly asked: OpenWithAsked;
  readonly chosen: string | undefined;
  readonly onChoose: (id: string) => void;
  /** Two presses on an app of a file. A press on a link's app only chooses it. */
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

const Rows = tiwi(TemplateList<OpenWithRec>)`
  grow
  min-h-0
  w-full
  py-1
`;

//
// Component.
//

export const OpenWithList: FC<OpenWithListProps> = props => {
  const { asked, chosen, onChoose, onOpen } = props;
  const frame = useRef<HostNode>(null);
  const list = useRef<HostNode>(null);
  const typed = useRef({ text: "", at: 0 });
  const isLink = asked.kind === "link";
  const apps: readonly OpenWithApp[] = useMemo(() => asked.kind === "link" ? asked.apps : [...asked.suggested, ...asked.others], [asked]);
  const ids = useMemo(() => apps.map(app => app.id), [apps]);
  const icons = useMemo(() => new Map(apps.flatMap(app => app.icon ? [[app.id, app.icon] as const] : [])), [apps]);
  const { pictures } = useAppIcons(ids, icons, ICON);

  const rows = useMemo(() => {
    // The names that more than one app is shown under, whatever their case or the width of their
    // letters: those rows say their ids. Unseen characters and extra spaces are gone already
    // (`asker`). Letters of other alphabets that look alike are told as different.
    const alike = (name: string) => name.normalize("NFKC").toLowerCase();
    const names = apps.map(app => alike(asker(app.name, app.id).name));
    const appRow = (app: OpenWithApp): OpenWithRec => {
      const said = asker(app.name, app.id);
      const picture = pictures.get(app.id);
      const shape = picture && iconShape(picture);
      // What the person chose is told apart from what is merely used at present.
      const mark = asked.kind !== "file" || app.id !== asked.defaultId ? ""
        : asked.defaultFrom === "person" ? t.string`Your default` : t.string`Used now`;
      const link = isLink ? app as OpenWithLinkApp : undefined;
      const source = link ? plain(link.source) : "";
      const appId = plain(app.id);
      const isTitleId = said.isId || app.name === app.id;
      const isNoteId = !isTitleId && names.indexOf(alike(said.name)) !== names.lastIndexOf(alike(said.name));
      const isRefused = link !== undefined && !link.canOpen;
      const title = isTitleId ? appId : said.name;
      // Where a link's app is from and its id are heard, and not written.
      const spoken = [
        title,
        mark,
        link ? t.string`From ${source}` : "",
        !isTitleId && (link || isNoteId) ? t.string`Its ID is ${appId}.` : "",
        isRefused ? t.string`Can’t be opened from a link.` : "",
      ].filter(word => word !== "").join(", ");
      return {
        key: app.id, isApp: true, isHeading: false, title, isTitleId, note: isNoteId ? appId : mark, isNoteId,
        spoken,
        isChosen: app.id === chosen, isDisabled: isRefused,
        hasPlate: picture === undefined,
        square: shape === "square" ? picture : undefined,
        cut: shape === "tile" ? picture : undefined,
        whole: shape === "other" ? picture : undefined,
      };
    };
    // All of a link's apps declare its kind: they are the suggested ones.
    if (asked.kind === "link") {
      return [heading("h:suggested", t.string`Suggested`, ""), ...asked.apps.map(appRow)];
    }
    return [
      ...(asked.suggested.length > 0 ? [heading("h:suggested", t.string`Suggested`, ""), ...asked.suggested.map(appRow)] : []),
      ...(asked.others.length > 0 ? [heading("h:others", t.string`Other Apps`, t.string`File type not listed`), ...asked.others.map(appRow)] : []),
    ];
  }, [asked, apps, chosen, pictures, isLink]);

  useLayoutEffect(() => {
    if (list.current && chosen !== undefined) {
      native.show(list.current, { visible: chosen });
    }
  }, [chosen]);

  // A press also gives the list the keyboard, as the library's lists do.
  const press = (id: string, count: number | undefined) => {
    if (rows.find(row => row.key === id)?.isDisabled !== false) {
      return;
    }
    if (frame.current) {
      native.focus(frame.current);
    }
    if (count === 2 && !isLink) {
      onOpen(id);
    } else {
      onChoose(id);
    }
  };
  // The row's handler is kept from the first render; it reaches the present choice through this.
  const live = useRef(press);
  live.current = press;

  const move = (e: KeyDownEvent) => {
    const open = rows.filter(row => row.isApp && !row.isDisabled);
    const at = open.findIndex(row => row.key === chosen);
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      const next = open[at < 0 ? 0 : at + (e.key === "ArrowDown" ? 1 : -1)];
      if (next) {
        onChoose(next.key);
      }
      return;
    }
    if (e.key.length !== 1 || e.cmd || e.ctrl) {
      return;
    }
    const now = Date.now();
    const text = (now - typed.current.at < TYPED_WITHIN_MS ? typed.current.text : "") + e.key.toLowerCase();
    typed.current = { text, at: now };
    const named = open.find(row => apps.find(app => app.id === row.key)?.name?.toLowerCase().startsWith(text) ?? row.key.toLowerCase().startsWith(text));
    if (named) {
      onChoose(named.key);
    }
  };

  return (
    <Frame
      ref={frame}
      role="listbox"
      aria-label={t`Apps`}
      focusable
      autoFocus={!isLink}
      keys={KEYS}
      style={{ h: heightFor(rows) }}
      testID="open-with-apps"
      onKeyDown={move}
    >
      <Rows
        items={rows}
        keyField="key"
        countedField="isApp"
        rowHeight={ROW}
        listRef={list}
        initialScroll={chosen !== undefined ? { visible: chosen } : undefined}
        testID="open-with-rows"
        row={r => <OpenWithRow r={r} testID="open-with" onPress={(id, count) => live.current(id, count)} />}
      />
    </Frame>
  );
};
