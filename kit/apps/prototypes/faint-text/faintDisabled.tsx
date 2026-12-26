// What cannot be used, one of each kind, for the faint text comparison (T862). Today a control
// fades, by 40% in light and 65% in dark, and a word with no control around it (a sidebar's row, a
// link) takes the third gray. Proposed: one color for all of them, the first ink at 40%. A word or
// an icon takes the color; a control with a surface of its own fades by the same 40%, which brings
// its label to it.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, type Text, t } from "@rouge-kit/intl";
import { Button, Checkbox, Column, Icon, IconButton, Row } from "@rouge-kit/components";
import { monitor, share } from "@rouge-kit/icons";
import type { FaintLook } from "./faint-look.ts";

//
// Types.
//

interface Sample {
  readonly key: string;
  readonly name: Text;
  readonly drawing: ReactNode;
}

//
// Props.
//

interface FaintDisabledProps {
  readonly look: FaintLook;
}

//
// Style.
//

const Content = tiwi(Row)`
  w-full
  justify-between
  px-4
  py-3
  rounded-xl
  corner-continuous
  bg-window-content
`;

const Case = tiwi(Column)`
  items-start
  gap-2
`;

const Slot = tiwi(Row)`
  items-center
  h-6
`;

const Name = tiwi.text`
  text-xs
  text-secondary
`;

// The library's own control, drawn as if it could be used, under the fade of the look.
const Faded = tiwi(Row)`
  ${{
    fade: {
      today: "opacity-disabled",
      proposed: "opacity-40",
    },
  }}
`;

const Word = tiwi(Row)`
  items-center
  gap-1.5

  ${{
    look: {
      today: "text-tertiary",
      proposed: `
        text-black/36
        dark:text-white/36
      `,
    },
  }}
`;

const WordText = tiwi.text`
  text-xs

  ${{
    link: "underline",
  }}
`;

//
// Component.
//

export const FaintDisabled: FC<FaintDisabledProps> = props => {
  const { look } = props;
  const samples: Sample[] = [
    { key: "button", name: t`Button`, drawing: <Faded $fade={look}><Button>Eject</Button></Faded> },
    { key: "primary", name: t`Main button`, drawing: <Faded $fade={look}><Button variant="primary">Save</Button></Faded> },
    { key: "icon", name: t`Icon button`, drawing: <Faded $fade={look}><IconButton icon={share} label={t`Share`} /></Faded> },
    { key: "checkbox", name: t`Checkbox`, drawing: <Faded $fade={look}><Checkbox isInitiallyChecked>Include comments</Checkbox></Faded> },
    { key: "row", name: t`Sidebar row`, drawing: <Word $look={look}><Icon icon={monitor} size={16} /><WordText><Tr>Network</Tr></WordText></Word> },
    { key: "link", name: t`Link`, drawing: <Word $look={look}><WordText $link><Tr>Learn more</Tr></WordText></Word> },
  ];
  return (
    <Content>
      {samples.map(sample => (
        <Case key={sample.key}>
          <Slot>{sample.drawing}</Slot>
          <Name>{sample.name}</Name>
        </Case>
      ))}
    </Content>
  );
};
