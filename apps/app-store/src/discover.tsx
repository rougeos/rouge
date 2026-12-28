import type { FC } from "react";
import { Column, Icon, Pressable, Row } from "@rouge-kit/components";
import { chevronRight } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AppTile } from "./appTile.tsx";
import { StoreIcon } from "./storeIcon.tsx";
import type { Listing } from "./useMarket.ts";

//
// Props.
//

interface DiscoverProps {
  readonly art: typeof import("./storeArt.ts");
  readonly featured: Listing;
  readonly picks: readonly Listing[];
  readonly chart: readonly Listing[];
  readonly isCompact: boolean;
  readonly onSelect: (app: Listing) => void;
  readonly onBrowse: (id: string) => void;
}

//
// Style.
//

const Feature = tiwi(Pressable)`
  group
  flex
  flex-col
  min-w-0
  w-full
  shrink-0
  justify-between
  overflow-hidden
  rounded-2xl
  corner-continuous
  bg-fill-3
  focus-visible:ring-2
  ring-focus-ring
  ${{ compact: { yes: `
      h-[140px]
      p-4
    `, no: `
      h-[184px]
      p-6
    ` } }}
`;

const Artwork = tiwi(Image)`
  absolute
  inset-0
  w-full
  h-full
`;

const Shade = tiwi.view`
  absolute
  inset-0
  group-active:bg-scrim
`;

const Intro = tiwi(Column)`
  gap-1
  w-[48%]
`;

const Eyebrow = tiwi.text`
  text-white
  text-[13px]
  leading-4
  font-semibold
`;

const Headline = tiwi.text`
  text-white
  font-bold
  whitespace-normal
  ${{ compact: { yes: `
      text-[22px]
      leading-6
    `, no: `
      text-[32px]
      leading-9
    ` } }}
`;

const Byline = tiwi(Row)`
  items-center
  gap-2
`;

const Name = tiwi.text`
  text-white
  text-[15px]
  font-semibold
`;

const Heading = tiwi(Row)`
  items-center
  justify-between
`;

const Title = tiwi.text`
  text-[19px]
  leading-6
  font-bold
  text-primary
`;

const More = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  gap-1
  py-1
  ps-2
  pe-1
  rounded-md
  corner-continuous
  active:bg-fill-3
  focus-visible:ring-2
  ring-focus-ring
`;

const Link = tiwi.text`
  text-[13px]
  font-medium
  text-primary
`;

const Section = tiwi(Column)`
  gap-2
`;

const Pair = tiwi(Row)`
  gap-4
  w-full
`;

const Shelf = tiwi(Column)`
  flex-1
  gap-2
  min-w-0
`;

const Collection = tiwi(Pressable)`
  group
  flex
  flex-col
  min-w-0
  flex-1
  h-[76px]
  justify-end
  pb-3
  px-3
  overflow-hidden
  rounded-xl
  corner-continuous
  focus-visible:ring-2
  ring-focus-ring
`;

const Shadow = tiwi.view`
  absolute
  inset-0
  rounded-xl
  corner-continuous
  border-hairline
  border-line-1
  dark:border-line-2
  bg-linear-to-t
  from-black/75
  via-black/60
  via-30%
`;

const Caption = tiwi.text`
  text-[15px]
  font-semibold
  text-white
  truncate
`;

//
// Component.
//

export const Discover: FC<DiscoverProps> = props => {
  const { art, featured, picks, chart, isCompact, onSelect, onBrowse } = props;
  const size = isCompact ? "yes" : "no";
  return (
    <>
      <Feature label={t`Featured app, ${featured.name}`} $compact={size} onPress={() => onSelect(featured)}>
        <Artwork source={art.ORBIT} fit="cover" isDecorative />
        <Shade />
        <Intro>
          <Eyebrow><Tr>Featured app</Tr></Eyebrow>
          <Headline $compact={size}>{t`The night sky,
up close`}</Headline>
        </Intro>
        <Byline>
          <StoreIcon icon={featured.icon} size={36} />
          <Name>{featured.name}</Name>
          <Icon icon={chevronRight} size={15} className="text-white" />
        </Byline>
      </Feature>
      <Pair>
        {["picks", "chart"].map(page => {
          const isRanked = page === "chart";
          const apps = isRanked ? chart : picks;
          return (
            <Shelf key={page}>
              <Heading>
                <Title role="heading">{isRanked ? t`Top Apps` : t`This Week’s Picks`}</Title>
                <More label={isRanked ? t`See all top apps` : t`See all picks`} onPress={() => onBrowse(page)}>
                  <Link><Tr>See All</Tr></Link>
                  <Icon icon={chevronRight} size={14} className="text-primary" />
                </More>
              </Heading>
              {apps.slice(0, 3).map((app, index) => (
                <AppTile key={app.id} app={app} rank={isRanked ? index + 1 : undefined} onPress={() => onSelect(app)} />
              ))}
            </Shelf>
          );
        })}
      </Pair>
      <Section>
        <Title role="heading"><Tr>Collections</Tr></Title>
        <Pair>
          {[t`Draw Something New`, t`Find Your Sound`, t`Out in the Field`].map((label, i) => (
            <Collection key={i} label={label} onPress={() => onBrowse(["draw", "sound", "field"][i])}>
              <Artwork source={art.COVERS[i]} fit="cover" isDecorative />
              <Shadow role="none" />
              <Shade role="none" />
              <Caption>{label}</Caption>
            </Collection>
          ))}
        </Pair>
      </Section>
    </>
  );
};
