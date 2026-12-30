// A row of the Open With dialog's list (openWithList.tsx): a heading, or an app to choose. A file's app
// and a link's are one row: the picture, the name, and a word at its end. For a file's that is whether
// it is the default. For a link's it is where the app is from, or its id where another in the list has
// the same name; an app that cannot be chosen is faded and says that in the word's place. It is a row
// of a template list: it uses no hook, and what it draws is in the record's fields.
import type { FC } from "react";
import { AppIconPicture, Row } from "@rouge-kit/components";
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
  /** At the row's end: that the app is the default, where a link's app is from, its id or that it
   *  cannot be chosen, or what a heading's apps lack. */
  readonly note: string;
  /** The note is an id: it keeps both its ends. */
  readonly isNoteId: boolean;
  /** What assistive technology calls the row: a template's row takes no description from its record,
   *  so it is the title and all that is said of the app. */
  readonly spoken: string;
  readonly isChosen: boolean;
  readonly isDisabled: boolean;
  /** The app's picture, by how it is drawn (`iconShape`), or the plate. */
  readonly hasPlate: boolean;
  readonly square: DecodedImage | undefined;
  readonly cut: DecodedImage | undefined;
  readonly whole: DecodedImage | undefined;
}

//
// Constants.
//

/** The side of an app's picture, in points. */
export const ICON = 24;

//
// Props.
//

interface OpenWithRowProps {
  readonly r: Fields<OpenWithRec>;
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

// Faded with an app that cannot be chosen.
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

// Never more than half the row, so that it pushes no name out; an id, which is longer, three fifths.
const Note = tiwi.text`
  shrink-0
  max-w-[50%]
  text-sm
  text-secondary
  truncate

  ${{
    middle: `
      truncate-middle
      max-w-[60%]
    `,
  }}
`;

//
// Component.
//

export const OpenWithRow: FC<OpenWithRowProps> = props => {
  const { r, testID, onPress } = props;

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
              {when(r.hasPlate, <AppIconPicture picture={undefined} size={ICON} isDimmed={false} />)}
              {when(r.square, <AppIconPicture picture={{ image: r.square!, shape: "square" }} size={ICON} isDimmed={false} />)}
              {when(r.cut, <AppIconPicture picture={{ image: r.cut!, shape: "tile" }} size={ICON} isDimmed={false} />)}
              {when(r.whole, <AppIconPicture picture={{ image: r.whole!, shape: "other" }} size={ICON} isDimmed={false} />)}
            </Picture>
            <Title role="none" $disabled={r.isDisabled}>
              <Name $middle={r.isTitleId}>{r.title}</Name>
            </Title>
            <Note $middle={r.isNoteId}>{r.note}</Note>
          </Line>
        </Outer>
      ))}
    </Item>
  );
};
