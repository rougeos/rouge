import { useEffect, useMemo, type FC } from "react";
import { Column, Icon, Pressable, Row } from "@rouge-kit/components";
import { arrowRight, waves } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { shoreline } from "./shoreline.ts";
import type { Page } from "./types.ts";

//
// Props.
//

interface JournalProps {
  readonly pages: readonly Page[];
  readonly page: Page;
  readonly onVisit: (page: Page) => void;
}

//
// Style.
//

const Paper = tiwi(Column)`
  flex-1
  bg-[#fbf9f3]
  text-[#1b3635]
  dark:bg-[#172828]
  dark:text-[#f6f1e7]
  px-10
  pb-8
`;

const Masthead = tiwi(Row)`
  items-center
  h-20
  gap-6
`;

const Mark = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  gap-2
  active:bg-fill-2
  focus-visible:ring-2
  ring-focus-ring
`;

const Brand = tiwi.text`
  text-[21px]
  font-bold
`;

const Space = tiwi.view`
  flex-1
`;

const Section = tiwi(Pressable)`
  py-2
  active:bg-fill-2
  focus-visible:ring-2
  ring-focus-ring
`;

const Name = tiwi.text`
  text-sm
  font-medium
`;

const Cover = tiwi(Image)`
  w-full
  h-0
  flex-1
  min-h-0
`;

const Copy = tiwi(Column)`
  gap-3
  pt-6
`;

const Eyebrow = tiwi.text`
  text-[12px]
  font-semibold
  text-[#93623a]
  dark:text-[#e5b08b]
`;

const Heading = tiwi.text`
  text-[42px]
  leading-[48px]
  font-semibold
`;

const End = tiwi(Row)`
  items-center
  gap-10
  justify-between
`;

const Introduction = tiwi.text`
  text-[16px]
  leading-[24px]
  whitespace-normal
  flex-1
  max-w-[550px]
`;

const Next = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  gap-3
  rounded-full
  px-5
  h-10
  bg-[#244846]
  text-[#fbf9f3]
  dark:bg-[#eae7db]
  dark:text-[#173230]
  active:bg-[#528e84]
  focus-visible:ring-2
  ring-focus-ring
`;

//
// Component.
//

export const Journal: FC<JournalProps> = props => {
  const { pages, page, onVisit } = props;
  const picture = useMemo(() => shoreline(page.scene), [page.scene]);
  useEffect(() => () => picture.release(), [picture]);
  const next = pages[(pages.indexOf(page) + 1) % pages.length];

  return (
    <Paper role="main" aria-label={page.title}>
      <Masthead role="navigation" aria-label={t`Northlight`}>
        <Mark label={t`Northlight`} onPress={() => onVisit(pages[0])}>
          <Icon icon={waves} size={26} stroke={2.25} />
          <Brand><Tr>Northlight</Tr></Brand>
        </Mark>
        <Space role="none" />
        {[pages[0], pages[2], pages[4], pages[6]].map(item => (
          <Section key={item.address} label={item.section} onPress={() => onVisit(item)}>
            <Name>{item.section}</Name>
          </Section>
        ))}
      </Masthead>
      <Cover source={{ pixels: picture }} fit="cover" label={t.string`A sailboat between wooded islands`} />
      <Copy role="none">
        <Eyebrow><Tr>Issue 04   /   {page.section}</Tr></Eyebrow>
        <Heading role="heading">{page.title}</Heading>
        <End role="none">
          <Introduction>{page.introduction}</Introduction>
          <Next label={t`Read ${next.title}`} onPress={() => onVisit(next)} testID="journal-next">
            <Name><Tr>Next story</Tr></Name>
            <Icon icon={arrowRight} />
          </Next>
        </End>
      </Copy>
    </Paper>
  );
};
