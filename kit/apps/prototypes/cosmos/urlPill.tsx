// The address in the sidebar: the site's name. A press opens the palette with the whole address.
import type { FC } from "react";
import { Icon, Pressable } from "@rouge-kit/components";
import { globe, search } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { LoadingLight } from "./loadingLight.tsx";

//
// Props.
//

interface UrlPillProps {
  readonly address: string | undefined;
  /** How far the page is, while it loads. */
  readonly load: number | undefined;
  readonly isOpen: boolean;
  readonly onPress: () => void;
}

//
// Style.
//

const Pill = tiwi(Pressable)`
  relative
  flex
  flex-row
  flex-1
  min-w-0
  items-center
  h-7
  gap-2
  px-2.5
  rounded-md
  corner-continuous
  bg-fill-2
  text-secondary
  active:bg-fill-3
  focus-visible:ring-2
  ring-focus-ring
`;

const Site = tiwi.text`
  flex-1
  min-w-0
  text-sm
  leading-5
  text-primary
  truncate

  ${{
    empty: `text-secondary`,
  }}
`;

//
// Component.
//

export const UrlPill: FC<UrlPillProps> = props => {
  const { address, load, isOpen, onPress } = props;
  const site = address?.split("/")[0];

  return (
    <Pill label={site ? t`Address, ${site}` : t`Search or Enter Address`} isOpen={isOpen} popup="dialog" testID="cosmos-pill" onPress={onPress}>
      {load !== undefined && <LoadingLight share={load} />}
      <Icon icon={site ? globe : search} size={14} />
      <Site $empty={!site}>{site ?? t`Search or Enter Address`}</Site>
    </Pill>
  );
};
