// A row of the Open With dialog's list (openWithList.tsx): a heading, or an app to choose with its
// picture and its name. A file's app may have a word at the row's end. A link's app says under its name
// where it is from and its id, which are always seen, and why it cannot be chosen, on a line of its own,
// so that it takes no room from them. It is a row of a template list: it uses no hook, and what it
// draws is in the record's fields.
import type { FC } from "react";
import { AppIconPicture, Column, Row } from "@rouge-kit/components";
import { when, type DecodedImage, type Fields } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

/** A row's record. */
export interface OpenWithRec {
  readonly key: string;
  readonly isApp: boolean;
  readonly isHeading: boolean;
  /** The app's name, or its id where it has none; a heading's words. */
  readonly title: string;
  /** The title is the id: it keeps both its ends, and is not written twice. */
  readonly isTitleId: boolean;
  /** At the end of the name's line: that the app is the default, or what a heading's apps lack. */
  readonly note: string;
  /** "From …", for a link's app; empty for a file's. */
  readonly from: string;
  readonly hasFrom: boolean;
  /** A link's app's id, where the title is its name. */
  readonly appId: string;
  readonly hasAppId: boolean;
  /** Why it cannot be chosen; empty where it can. */
  readonly reason: string;
  readonly hasReason: boolean;
  /** What assistive technology calls the row: a template's row takes no description from its record,
   *  so it is the title and all that is said under it. */
  readonly spoken: string;
  readonly isChosen: boolean;
  readonly isDisabled: boolean;
  /** About how tall the row is drawn, in points: what the list's height is made of. */
  readonly height: number;
  /** The app's picture, by how it is drawn (`iconShape`), or the plate. */
  readonly hasPlate: boolean;
  readonly square: DecodedImage | undefined;
  readonly cut: DecodedImage | undefined;
  readonly whole: DecodedImage | undefined;
}

//
// Props.
//

interface OpenWithRowProps {
  readonly r: Fields<OpenWithRec>;
  /** The side of the pictures, in points: the same for every row of a list. */
  readonly iconSize: number;
  readonly testID: string;
  readonly onPress: (key: string, count: number | undefined) => void;
}

//
// Style.
//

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

// An app that cannot be chosen is faded; why it cannot is not.
const Picture = tiwi.view`
  shrink-0

  ${{
    disabled: "opacity-disabled",
  }}
`;

const Lines = tiwi(Column)`
  flex-1
  min-w-0
`;

// Faded with an app that cannot be chosen: a link's row has no word at the end of this line.
const NameLine = tiwi(Row)`
  items-center
  gap-2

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

const Note = tiwi.text`
  shrink-0
  text-sm
  text-secondary
`;

// Read whole: a long one takes a second line.
const Source = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

// An id keeps both its ends: the middle is what is cut.
const Id = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  truncate-middle
`;

const Reason = tiwi.text`
  text-[12px]
  leading-[16px]
  text-primary
  whitespace-normal
`;

//
// Component.
//

export const OpenWithRow: FC<OpenWithRowProps> = props => {
  const { r, iconSize, testID, onPress } = props;

  return (
    <Item role="none">
      {when(r.isHeading, (
        <Heading role="none">
          <HeadingTitle>{r.title}</HeadingTitle>
          <HeadingNote>{r.note}</HeadingNote>
        </Heading>
      ))}
      {when(r.isApp, (
        <Outer role="none">
          <Line
            role="option"
            aria-label={r.spoken}
            aria-selected={r.isChosen}
            aria-disabled={r.isDisabled}
            pressSelects
            focusable={false}
            $chosen={r.isChosen}
            testID={`${testID}-${r.key}`}
            onPress={(e?: { readonly count: number }) => onPress(String(r.key), e?.count)}
          >
            <Picture role="none" $disabled={r.isDisabled}>
              {when(r.hasPlate, <AppIconPicture picture={undefined} size={iconSize} isDimmed={false} />)}
              {when(r.square, <AppIconPicture picture={{ image: r.square!, shape: "square" }} size={iconSize} isDimmed={false} />)}
              {when(r.cut, <AppIconPicture picture={{ image: r.cut!, shape: "tile" }} size={iconSize} isDimmed={false} />)}
              {when(r.whole, <AppIconPicture picture={{ image: r.whole!, shape: "other" }} size={iconSize} isDimmed={false} />)}
            </Picture>
            <Lines role="none">
              <NameLine role="none" $disabled={r.isDisabled}>
                <Name $middle={r.isTitleId}>{r.title}</Name>
                <Note>{r.note}</Note>
              </NameLine>
              {when(r.hasFrom, <Source>{r.from}</Source>)}
              {when(r.hasAppId, <Id>{r.appId}</Id>)}
              {when(r.hasReason, <Reason>{r.reason}</Reason>)}
            </Lines>
          </Line>
        </Outer>
      ))}
    </Item>
  );
};
