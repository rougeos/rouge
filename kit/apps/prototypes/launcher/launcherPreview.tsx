// The preview beside candidate A's results (T143), as Spotlight's from 2014 to 2024: the selected
// row's icon, its name and what it is, large enough to be sure before Return. A calculation shows
// its answer large. It reads only the selected row: nothing in it can change the list.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Icon } from "@rouge-kit/components";
import type { ResultItem } from "./catalog.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface LauncherPreviewProps {
  readonly item: ResultItem | undefined;
}

//
// Style.
//

const Layout = tiwi(Column)`
  grow
  w-0
  items-center
  justify-center
  gap-3
  px-6
`;

const Tile = tiwi.view`
  size-16
  items-center
  justify-center
  rounded-2xl
  corner-continuous
  text-white

  ${{
    hue: {
      blue: "bg-[#3b82c4]",
      green: "bg-[#3faa5a]",
      red: "bg-[#d4513f]",
      orange: "bg-[#e08a2c]",
      violet: "bg-[#7c5cc4]",
      teal: "bg-[#2f9e9a]",
      gray: "bg-[#6b7280]",
      pink: "bg-[#d0508a]",
      none: "text-secondary",
    },
  }}
`;

const Title = tiwi.text`
  w-full
  text-center
  text-base
  font-semibold
  text-primary
  line-clamp-2
  whitespace-normal

  ${{
    large: `
      text-xl
      tabular-nums
    `,
  }}
`;

const Line = tiwi.text`
  w-full
  text-center
  text-xs
  text-secondary
  truncate
`;

//
// Component.
//

export const LauncherPreview: FC<LauncherPreviewProps> = props => {
  const { item } = props;
  if (!item) {
    return <Layout role="none" />;
  }
  const isComputed = item.kind === "calculation" || item.kind === "conversion";
  const size = "size" in item && typeof item.size === "string" ? item.size : "";

  return (
    <Layout role="none" testID="launcher-preview">
      <Tile role="none" $hue={item.hue ?? "none"}>
        <Icon icon={item.icon} size={item.hue ? 36 : 48} stroke={item.hue ? 1.75 : 1.25} />
      </Tile>
      <Title $large={isComputed}>{isComputed ? `= ${item.title}` : item.title}</Title>
      <Line>{isComputed ? item.detail : strings.kind[item.kind]}</Line>
      {isComputed || item.kind === "app" || item.detail === "" ? null : <Line>{item.detail}</Line>}
      {size === "" ? null : <Line>{size}</Line>}
      {isComputed ? <Line>{strings.returnCopies}</Line> : null}
    </Layout>
  );
};
