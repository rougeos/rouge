// The state of something the system does by itself, at the top of its section: the backup, the
// system's update, the battery. A row as any other, with a large tile, the state in words, a line
// under it, and then either how far along it is (progress, a level) or the one action that the
// state calls for.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { Button, SectionRow } from "@rouge-kit/components";
import type { Hue } from "./catalog.ts";
import { AreaTile } from "./areaTile.tsx";

//
// Props.
//

interface StatusPanelProps {
  readonly icon: IconData;
  readonly hue: Hue;
  readonly headline: string;
  readonly detail: string | undefined;
  /** A share from 0 to 1 drawn as a bar under the lines (progress, a level). */
  readonly meter: number | undefined;
  readonly isWarning?: boolean;
  readonly isMarked: boolean;
  readonly action: string | undefined;
  readonly testID: string;
}

//
// Style.
//

const Track = tiwi.view`
  h-1.5
  w-full
  rounded-full
  bg-fill-3
  overflow-hidden
`;

const Fill = tiwi.view`
  h-full
  rounded-full
  bg-accent
`;

//
// Component.
//

export const StatusPanel: FC<StatusPanelProps> = props => {
  const { icon, hue, headline, detail, meter, isWarning, isMarked, action, testID } = props;

  return (
    <SectionRow label={headline} detail={detail} picture={<AreaTile icon={icon} hue={hue} size="large" />} isWarning={isWarning} isWide={meter != null} isMarked={isMarked} testID={testID}>
      {meter != null ? <Track role="none"><Fill role="none" style={{ w: `${Math.round(meter * 100)}%` }} /></Track> : null}
      {meter == null && action != null ? <Button testID={`${testID}-action`}>{action}</Button> : null}
    </SectionRow>
  );
};
