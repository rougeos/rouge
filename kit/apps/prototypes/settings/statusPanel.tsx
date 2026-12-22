// The state of something the system does by itself, at the top of its pane (LOCAL, for T279: a
// "status header"): the backup, the system's update, the battery. A large tile, one line that
// says the state in words, a line of detail under it, an optional bar of progress or level, and
// the one action that state calls for at the end.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { Button, Column, Row } from "@rouge-kit/components";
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
  /** A share from 0 to 1 drawn as a bar under the detail (progress, a level). */
  readonly meter: number | undefined;
  readonly isWarning?: boolean;
  readonly action: string | undefined;
  readonly testID: string;
  readonly onAction?: () => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-3
  w-full
  py-3
`;

const Texts = tiwi(Column)`
  grow
  shrink
  gap-0.5
`;

const Headline = tiwi.text`
  text-sm
  font-semibold
  text-primary
  whitespace-normal

  ${{
    warning: "text-danger",
  }}
`;

const Detail = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Track = tiwi.view`
  mt-1.5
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
  const { icon, hue, headline, detail, meter, isWarning, action, testID, onAction } = props;

  return (
    <Layout role="group" aria-label={headline} testID={testID}>
      <AreaTile icon={icon} hue={hue} size="large" />
      <Texts role="none">
        <Headline role="status" $warning={isWarning}>{headline}</Headline>
        {detail != null ? <Detail>{detail}</Detail> : null}
        {meter != null ? <Track role="none"><Fill role="none" style={{ w: `${Math.round(meter * 100)}%` }} /></Track> : null}
      </Texts>
      {action != null ? <Button onPress={onAction} testID={`${testID}-action`}>{action}</Button> : null}
    </Layout>
  );
};
