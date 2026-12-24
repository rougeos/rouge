// The page that sets the old and the new emoji size side by side in text fields (T131), a dev-only
// trial on its branch, not to land as it is. What is fake: the text in the fields is made up.
// The Mac's emoji are not one size for the text's: Core Text draws them at 1.25 em up to 16 pt, then
// less and less, and at 1 em from 24 pt. The new size is 1 em at every size.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, SearchField, TextArea, TextInput } from "@rouge-kit/components";
import { Tr, t } from "@rouge-kit/intl";
import { SizePair } from "./sizePair.tsx";
import { useBothSizes } from "./useBothSizes.ts";

//
// Constants.
//

const LINE = "Lunch on Thursday 🍕 see you there 😀👍";

const MESSAGE = "Are we still on for Saturday? 🏕️ I'll bring the tent ⛺ and the stove; can you get food 🥖🧀🍎? Weather says ☀️ then 🌧️ on Sunday, so pack a jacket 🧥 See you at 8 👋🏽";

//
// Style.
//

const Layout = tiwi(Column)`
  gap-5
`;

const Heads = tiwi(Row)`
  gap-6
  pl-[154px]
`;

const Head = tiwi(Column)`
  w-[340px]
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

//
// Component.
//

export const BothSizes: FC = () => {
  const { isGiven } = useBothSizes();

  if (!isGiven) {
    return <Note><Tr>No two sizes to compare: the canvas was started without the fonts of both (kit/apps/prototypes/dev/emoji-roles.py).</Tr></Note>;
  }

  return (
    <Layout>
      <Heads>
        <Head>
          <Title><Tr>Old size</Tr></Title>
          <Note><Tr>As published: at these text sizes, about 95% of the Mac's emoji</Tr></Note>
        </Head>
        <Head>
          <Title><Tr>New size</Tr></Title>
          <Note><Tr>84% of the old: at these text sizes, about 80% of the Mac's emoji</Tr></Note>
        </Head>
      </Heads>
      <SizePair title={<Tr>Small</Tr>} detail={<Tr>12 pt text</Tr>}>
        <TextInput label={t`Message`} defaultValue={LINE} size="small" spelling="off" />
      </SizePair>
      <SizePair title={<Tr>Regular</Tr>} detail={<Tr>13 pt text</Tr>}>
        <TextInput label={t`Message`} defaultValue={LINE} size="regular" spelling="off" />
      </SizePair>
      <SizePair title={<Tr>Large</Tr>} detail={<Tr>14 pt text</Tr>}>
        <TextInput label={t`Message`} defaultValue={LINE} size="large" spelling="off" />
      </SizePair>
      <SizePair title={<Tr>Search field</Tr>} detail={<Tr>13 pt text</Tr>}>
        <SearchField defaultValue="Trip photos 🏔️📷" />
      </SizePair>
      <SizePair title={<Tr>Text area</Tr>} detail={<Tr>13 pt text</Tr>}>
        <TextArea label={t`Message`} defaultValue={MESSAGE} minLines={4} maxLines={4} spelling="off" />
      </SizePair>
    </Layout>
  );
};
