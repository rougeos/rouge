// The surface's content: the row in the middle of it, once its width is known.
import { useEffect, useRef, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { useViewSize, type HostNode } from "@rouge-kit/react";
import { SwitcherRow } from "./switcherRow.tsx";
import { useSwitcher } from "./useSwitcher.ts";

//
// Props.
//

interface SwitcherPanelProps {
  readonly testID: string;
}

//
// Style.
//

const Room = tiwi.view`
  flex
  size-full
  items-center
  justify-center
`;

//
// Component.
//

export const SwitcherPanel: FC<SwitcherPanelProps> = props => {
  const { testID } = props;
  const { choice, drawn, pick } = useSwitcher();
  const room = useRef<HostNode>(null);
  const width = useViewSize(room)?.width;
  const isWhole = width !== undefined;

  // At each new state: said once its picture is with the compositor.
  useEffect(() => drawn(isWhole), [choice?.items, choice?.selected, isWhole]);

  return (
    <Room ref={room}>
      {choice && width !== undefined ? <SwitcherRow items={choice.items} selected={choice.selected} width={width} testID={testID} onPick={pick} /> : null}
    </Room>
  );
};
