// A wrapping text beside a button, with names that have nowhere to break: a file's name in a
// sentence, as Files shows it at its narrowest window. The words wrap between words, a name longer
// than its line breaks between its characters, and the button stays clear of both.
import { entry } from "@rouge-kit/canvas";
import * as icons from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";

//
// Constants.
//

/** A name with nowhere to break. */
const UNBROKEN = `${"Lighthouse_".repeat(21)}Dawn.jpg`;

/** The names: each caption, the id its row's elements start with, and the name itself. */
const NAMES = [
  { title: "Short", id: "short", name: "Dawn.jpg" },
  { title: "With spaces", id: "spaced", name: `${"Lighthouse ".repeat(12)}Dawn.jpg` },
  { title: "Nowhere to break", id: "unbroken", name: UNBROKEN },
  { title: "Accents, each its own code point", id: "accents", name: `${"Cre\u0300me_bru\u0302le\u0301e_".repeat(14)}Dawn.jpg` },
] as const;

/** A family, one emoji joined from three. */
const FAMILY = "\u{1F469}\u200D\u{1F469}\u200D\u{1F467}";

/** Two spellings of one text, for the check that a line never breaks inside a character: they are
 *  drawn the same only if no accent leaves its letter and no joined emoji comes apart. The accents
 *  are composed letters, then letters and marks. The emoji have a place to break between them,
 *  then none (a word joiner), so that only the break inside a word is left. */
const SPELLINGS = [
  { id: "accents", plain: "Cr\u00E8me_br\u00FBl\u00E9e_".repeat(8), other: "Cre\u0300me_bru\u0302le\u0301e_".repeat(8) },
  { id: "family", plain: Array(16).fill(FAMILY).join("\u200B"), other: Array(16).fill(FAMILY).join("\u2060") },
] as const;
const NARROW = ["60", "75", "100"] as const;

//
// Style.
//

const Stage = tiwi(Column)`
  gap-6
  p-6
`;

const Case = tiwi(Column)`
  gap-1.5
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

// The row of a message: an icon, a column of text that takes what is left, a button.
const Message = tiwi(Row)`
  items-center
  gap-3
  w-[448px]
  px-4
  py-3
  rounded-lg
  corner-continuous
  bg-surface-1
`;

const Words = tiwi(Column)`
  flex-1
  gap-1
`;

const Title = tiwi.text`
  text-sm
  font-semibold
`;

const Explanation = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

const Name = tiwi.text`
  font-medium
  text-primary
`;

const Clamped = tiwi(Explanation)`
  line-clamp-2
`;

const Pairs = tiwi(Row)`
  items-start
  gap-12
  p-6
`;

const Pair = tiwi(Row)`
  gap-12
`;

const Narrow = tiwi.view`
  shrink-0

  ${{
    w: {
      "60": `w-[60px]`,
      "75": `w-[75px]`,
      "100": `w-[100px]`,
    },
  }}
`;

//
// Component.
//

export const LongNames = entry("Text: long names", () => (
  <Preview>
    <Stage>
      {NAMES.map(({ title, id, name }) => (
        <Case key={id}>
          <Caption>{title}</Caption>
          <Message testID={`${id}-row`}>
            <Icon icon={icons.info} />
            <Words>
              <Title>No app available</Title>
              <Explanation testID={`${id}-text`}>{`No installed app can open “${name}”.`}</Explanation>
            </Words>
            <Button size="small" testID={`${id}-button`} onPress={() => {}}>Dismiss</Button>
          </Message>
        </Case>
      ))}
      <Case>
        <Caption>Nowhere to break, a styled run</Caption>
        <Message testID="run-row">
          <Icon icon={icons.info} />
          <Words>
            <Title>No app available</Title>
            <Explanation testID="run-text">No installed app can open <Name>{UNBROKEN}</Name>.</Explanation>
          </Words>
          <Button size="small" testID="run-button" onPress={() => {}}>Dismiss</Button>
        </Message>
      </Case>
      <Case>
        <Caption>Nowhere to break, two lines at most</Caption>
        <Message testID="clamped-row">
          <Icon icon={icons.info} />
          <Words>
            <Title>No app available</Title>
            <Clamped testID="clamped-text">{`No installed app can open “${UNBROKEN}”.`}</Clamped>
          </Words>
          <Button size="small" testID="clamped-button" onPress={() => {}}>Dismiss</Button>
        </Message>
      </Case>
    </Stage>
  </Preview>
), { group: "Components/Text", size: "content" });

// For the picture check only (test/long-names.mjs).
export const LongNameSpellings = entry("Text: long names, two spellings", () => (
  <Preview>
    {SPELLINGS.map(({ id, plain, other }) => (
      <Pairs key={id}>
        {NARROW.map(w => (
          <Pair key={w}>
            <Narrow $w={w}><Explanation testID={`${id}-${w}-plain`}>{plain}</Explanation></Narrow>
            <Narrow $w={w}><Explanation testID={`${id}-${w}-other`}>{other}</Explanation></Narrow>
          </Pair>
        ))}
      </Pairs>
    ))}
  </Preview>
), { group: "Lab/Fixtures", size: "content", hidden: true });
