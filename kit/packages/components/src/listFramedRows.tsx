// The rows of a framed list (list.tsx, `variant="framed"`): headings, and under them items of one
// line each, a picture, the title and a note at the end. It is a template list, so that of 150 items
// only those near the view are built. What an app's row draws is in the record's fields. The
// selection, the keys and the focus are the List's, which draws this inside its frame.
//
// A second line under the title (an account's address) would be a second text in the Texts place
// here, on a taller row, with one height for the whole list: not drawn yet.
import { useEffect, useMemo, useRef, type FC, type Ref } from "react";
import type { Icon as IconData } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { TemplateList, when, type DecodedImage, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { iconShape } from "./app-icons.ts";
import { AppIconPicture } from "./appIconPicture.tsx";
import { DrawnIconPicture } from "./drawnIconPicture.tsx";
import { framedFaults, FRAMED_ROW, sectionItems } from "./list-framed.ts";
import type { ListRecord, ListSection } from "./list.tsx";
import { Row } from "./row.tsx";
import type { Mods } from "./selection.ts";
import { useAppIcons } from "./useAppIcons.ts";

//
// Types.
//

interface FramedRecord {
  readonly key: string;
  readonly isItem: boolean;
  readonly isHeading: boolean;
  readonly title: string;
  /** The title keeps both its ends. */
  readonly isTitleMiddle: boolean;
  /** At the row's end; a heading's note. */
  readonly note: string;
  readonly isNoteMiddle: boolean;
  /** What assistive technology calls the row. */
  readonly spoken: string;
  readonly isSelected: boolean;
  readonly isDisabled: boolean;
  readonly isOutlined: boolean;
  readonly hasPicture: boolean;
  readonly hasPlate: boolean;
  readonly square: DecodedImage | undefined;
  readonly cut: DecodedImage | undefined;
  readonly whole: DecodedImage | undefined;
  readonly glyph: IconData | null;
  readonly drawing: DecodedImage | undefined;
}

//
// Constants.
//

/** The side of an app's picture, and of the place of an icon, in points. */
const PICTURE = 24;
const SIGN = 16;
const HEADING_REST: Omit<FramedRecord, "key" | "title" | "note"> = {
  isItem: false, isHeading: true, isTitleMiddle: false, isNoteMiddle: false, spoken: "", isSelected: false,
  isDisabled: false, isOutlined: false, hasPicture: false, hasPlate: false, square: undefined, cut: undefined,
  whole: undefined, glyph: null, drawing: undefined,
};

//
// Props.
//

interface ListFramedRowsProps {
  readonly sections: readonly ListSection[];
  /** The List's records of the sections' items, in their order. */
  readonly records: readonly ListRecord[];
  readonly shownRow: string | undefined;
  readonly shouldBounce: boolean;
  readonly listRef: Ref<HostNode>;
  readonly testID: string;
  readonly rowTestID: string;
  readonly onPress: (key: string, mods: Mods) => void;
  readonly onOpen: ((ids: string[]) => void) | undefined;
  readonly onMenu: ((key: string, at: { x: number; y: number }) => void) | undefined;
}

//
// Style.
//

const Rows = tiwi(TemplateList<FramedRecord>)`
  grow
  min-h-0
  w-full
  py-1

  ${{
    bounce: "bounce-always-y",
  }}
`;

const Item = tiwi.view`
  w-full
`;

const Heading = tiwi(Row)`
  items-end
  w-full
  h-7
  px-3
  pb-1
  gap-2
`;

const HeadingTitle = tiwi.text`
  flex-1
  min-w-0
  text-xs
  font-semibold
  text-secondary
  truncate-fade
`;

const HeadingNote = tiwi.text`
  shrink-0
  text-xs
  text-secondary
`;

const Outer = tiwi(Row)`
  w-full
  px-1
`;

const Line = tiwi(Row)`
  grow
  items-center
  gap-2
  min-h-9
  px-2
  py-1
  rounded-lg
  corner-continuous

  ${{
    chosen: `
      bg-fill-3
      inactive:bg-fill-2
    `,
  }}
`;

// Around the row a menu is about, when it is not selected (row-menu.ts).
const Outline = tiwi.view`
  absolute
  inset-0
  rounded-lg
  corner-continuous
  ring-2
  ring-focus-ring
  ring-inset
`;

// An item that cannot be chosen is faded; its note, which may say why, is not.
const Picture = tiwi.view`
  shrink-0

  ${{
    disabled: "opacity-disabled",
  }}
`;

const Sign = tiwi(Picture)`
  size-6
  items-center
  justify-center
`;

const Glyph = tiwi.icon`
  size-4
  shrink-0
`;

const Title = tiwi(Row)`
  flex-1
  min-w-0

  ${{
    disabled: "opacity-disabled",
  }}
`;

const Name = tiwi.text`
  flex-1
  min-w-0
  text-sm
  truncate-fade

  ${{
    middle: "truncate-middle",
  }}
`;

// Never more than three fifths of the row, so that it pushes no title out.
const Note = tiwi.text`
  shrink-0
  max-w-[60%]
  text-sm
  text-secondary
  truncate-fade

  ${{
    middle: "truncate-middle",
  }}
`;

//
// Component.
//

export const ListFramedRows: FC<ListFramedRowsProps> = props => {
  const { sections, records, shownRow, shouldBounce, listRef, testID, rowTestID, onPress, onOpen, onMenu } = props;
  const items = sectionItems(sections);
  const apps = useMemo(() => {
    const ids: string[] = [];
    const icons = new Map<string, AppIconFile>();
    for (const item of items) {
      if (item.app?.icon) {
        ids.push(item.id);
        icons.set(item.id, item.app.icon);
      }
    }
    return { ids, icons };
  }, [items]);
  const { pictures } = useAppIcons(apps.ids, apps.icons, PICTURE);

  // A record equal to the one the core has is that one, and is not sent again.
  const cache = useRef(new Map<string, FramedRecord>());
  const rows = useMemo(() => {
    const next = new Map<string, FramedRecord>();
    const keep = (made: FramedRecord) => {
      const old = cache.current.get(made.key);
      const rec = old && (Object.keys(made) as (keyof FramedRecord)[]).every(k => Object.is(old[k], made[k])) ? old : made;
      next.set(rec.key, rec);
      return rec;
    };
    let at = 0;
    const out = sections.flatMap(section => {
      const head = section.items.length > 0 && section.title !== ""
        ? [keep({ ...HEADING_REST, key: `section:${section.id}`, title: String(section.title), note: String(section.note ?? "") })]
        : [];
      return [...head, ...section.items.map(item => {
        const record = records[at++]!;
        const picture = pictures.get(item.id);
        const shape = picture && iconShape(picture);
        const isApp = item.app !== undefined;
        return keep({
          key: item.id, isItem: true, isHeading: false,
          title: record.title, isTitleMiddle: item.titleCut === "middle",
          note: record.accessory, isNoteMiddle: item.accessoryCut === "middle",
          spoken: item.spoken !== undefined ? String(item.spoken) : [record.title, record.accessory].filter(word => word !== "").join(", "),
          isSelected: record.isSelected, isDisabled: record.sel === "off", isOutlined: !!record.isOutlined,
          hasPicture: isApp,
          hasPlate: isApp && picture === undefined,
          square: shape === "square" ? picture : undefined,
          cut: shape === "tile" ? picture : undefined,
          whole: shape === "other" ? picture : undefined,
          glyph: isApp ? null : record.glyph,
          drawing: isApp ? undefined : record.drawing,
        });
      })];
    });
    cache.current = next;
    return out;
  }, [sections, records, pictures]);

  useEffect(() => {
    if (process.env.NODE_ENV !== "production") {
      framedFaults(sections).forEach(fault => console.warn(`[List] ${fault}`));
    }
  }, [sections]);

  // The template's handlers are captured once: they reach the present ones through this.
  const live = useRef(props);
  live.current = props;
  const press = (key: string, mods: Mods & { count?: number }) => {
    if (cache.current.get(key)?.isDisabled !== false) {
      return;
    }
    live.current.onPress(key, { shift: !!mods.shift, cmd: !!mods.cmd, alt: !!mods.alt });
    if (mods.count === 2) {
      live.current.onOpen?.([key]);
    }
  };

  return (
    <Rows
      // A template writes its row once: one that offers Open, or a menu, is another.
      key={`${onOpen !== undefined}-${onMenu !== undefined}`}
      items={rows}
      keyField="key"
      countedField="isItem"
      rowHeight={FRAMED_ROW}
      listRef={listRef}
      initialScroll={shownRow !== undefined ? { row: shownRow } : undefined}
      $bounce={shouldBounce}
      testID={`${testID}-list`}
      row={r => (
        <Item role="none">
          {when(r.isHeading, (
            <Heading role="none">
              <HeadingTitle>{r.title}</HeadingTitle>
              <HeadingNote>{r.note}</HeadingNote>
            </Heading>
          ))}
          {when(r.isItem, (
            <Outer role="none" onContextMenu={onMenu ? (at: { x: number; y: number }) => live.current.onMenu?.(String(r.key), at) : undefined}>
              <Line
                role="option"
                aria-label={r.spoken}
                aria-selected={r.isSelected}
                aria-disabled={r.isDisabled}
                onPress={(e: Mods & { count?: number }) => press(String(r.key), e ?? {})}
                accessibleActions={onOpen ? [{ name: t`Open`, isDisabled: r.isDisabled, onInvoke: () => live.current.onOpen?.([String(r.key)]) }] : undefined}
                pressSelects
                focusable={false}
                $chosen={r.isSelected}
                testID={`${rowTestID}-${r.key}`}
                onContextMenu={onMenu ? (at: { x: number; y: number }) => live.current.onMenu?.(String(r.key), at) : undefined}
              >
                {onMenu ? when(r.isOutlined, <Outline role="none" />) : undefined}
                {when(r.hasPicture, (
                  <Picture role="none" $disabled={r.isDisabled}>
                    {when(r.hasPlate, <AppIconPicture picture={undefined} size={PICTURE} isDimmed={false} />)}
                    {when(r.square, <AppIconPicture picture={{ image: r.square!, shape: "square" }} size={PICTURE} isDimmed={false} />)}
                    {when(r.cut, <AppIconPicture picture={{ image: r.cut!, shape: "tile" }} size={PICTURE} isDimmed={false} />)}
                    {when(r.whole, <AppIconPicture picture={{ image: r.whole!, shape: "other" }} size={PICTURE} isDimmed={false} />)}
                  </Picture>
                ))}
                {when(r.glyph, <Sign role="none" $disabled={r.isDisabled}><Glyph glyph={r.glyph!} stroke={1.75} /></Sign>)}
                {when(r.drawing, <Sign role="none" $disabled={r.isDisabled}><DrawnIconPicture picture={r.drawing!} size={SIGN} windows="all" testID={`${rowTestID}-${r.key}-drawing`} /></Sign>)}
                <Title role="none" $disabled={r.isDisabled}>
                  <Name $middle={r.isTitleMiddle}>{r.title}</Name>
                </Title>
                <Note $middle={r.isNoteMiddle}>{r.note}</Note>
              </Line>
            </Outer>
          ))}
        </Item>
      )}
    />
  );
};
