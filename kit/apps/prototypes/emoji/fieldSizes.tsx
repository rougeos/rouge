// The page that sets three emoji sizes side by side in text fields (T131), a dev-only trial on its
// branch, not to land as it is. What is fake: the text in the fields is made up.
// The Mac's emoji are not one size for the text's: Core Text draws them at 1.25 em up to 16 pt, then
// less and less, and at 1 em from 24 pt. The new size is 1 em at every size.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, SearchField, TextArea, TextInput } from "@rouge-kit/components";
import { Tr, t } from "@rouge-kit/intl";
import { ThreeSizes } from "./threeSizes.tsx";
import { useFieldSizes } from "./useFieldSizes.ts";

//
// Constants.
//

const LINE = "Lunch at noon 🍕 see you there 😀👍";

const MESSAGE = "Are we still on for Saturday? 🏕️ I'll bring the tent ⛺ and the stove; can you get food 🥖🧀🍎? Weather says ☀️ then 🌧️ on Sunday, so pack a jacket 🧥 See you at 8 👋🏽";

//
// Style.
//

const Layout = tiwi(Column)`
  gap-5
`;

const Heads = tiwi(Row)`
  gap-6
  pl-[124px]
`;

const Head = tiwi(Column)`
  w-[280px]
  gap-0.5
`;

const Title = tiwi.text`
  text-base
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const LargeText = tiwi.text`
  text-[28px]
  text-primary
`;

//
// Component.
//

export const FieldSizes: FC = () => {
  const { isGiven } = useFieldSizes();

  if (!isGiven) {
    return <Note><Tr>No sizes to compare: the canvas was started without the fonts (kit/apps/prototypes/dev/emoji-roles.py).</Tr></Note>;
  }

  return (
    <Layout>
      <Heads>
        <Head>
          <Title><Tr>Old size</Tr></Title>
          <Note><Tr>As the font is published. In these fields, about 95% of the Mac's</Tr></Note>
        </Head>
        <Head>
          <Title><Tr>New size</Tr></Title>
          <Note><Tr>84% of the old. In these fields, about 80% of the Mac's</Tr></Note>
        </Head>
        <Head>
          <Title><Tr>The Mac's size</Tr></Title>
          <Note><Tr>Ours, as large as the Mac draws its own: larger in small text only</Tr></Note>
        </Head>
      </Heads>
      <ThreeSizes title={<Tr>Small</Tr>} detail={<Tr>12 pt text</Tr>}>
        <TextInput label={t`Message`} defaultValue={LINE} size="small" spelling="off" />
      </ThreeSizes>
      <ThreeSizes title={<Tr>Regular</Tr>} detail={<Tr>13 pt text</Tr>}>
        <TextInput label={t`Message`} defaultValue={LINE} size="regular" spelling="off" />
      </ThreeSizes>
      <ThreeSizes title={<Tr>Large</Tr>} detail={<Tr>14 pt text</Tr>}>
        <TextInput label={t`Message`} defaultValue={LINE} size="large" spelling="off" />
      </ThreeSizes>
      <ThreeSizes title={<Tr>Search field</Tr>} detail={<Tr>13 pt text</Tr>}>
        <SearchField defaultValue="Trip photos 🏔️📷" />
      </ThreeSizes>
      <ThreeSizes title={<Tr>Text area</Tr>} detail={<Tr>13 pt text</Tr>}>
        <TextArea label={t`Message`} defaultValue={MESSAGE} minLines={5} maxLines={5} spelling="off" />
      </ThreeSizes>
      <ThreeSizes title={<Tr>A title</Tr>} detail={<Tr>28 pt text</Tr>} isLargeText>
        <LargeText>Lunch 🍕 at noon 😀</LargeText>
      </ThreeSizes>
    </Layout>
  );
};
