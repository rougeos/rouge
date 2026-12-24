// The library's button of a size, with its spaces drawn over it (T454): its sides, and its icon to
// its label, by the control scale (scale.ts).
import type { FC } from "react";
import { Button, useMetrics, type ControlSize } from "@rouge-kit/components";
import { copy } from "@rouge-kit/icons";
import { Marked } from "./marked.tsx";
import { SpaceMark } from "./spaceMark.tsx";

//
// Props.
//

interface MarkedButtonProps {
  readonly size: ControlSize;
}

//
// Component.
//

export const MarkedButton: FC<MarkedButtonProps> = props => {
  const { size } = props;
  const m = useMetrics(size);
  return (
    <Marked>
      <Button size={size} icon={copy}>Copy</Button>
      <SpaceMark value={m.pad} left={0} top={0} width={m.pad} height={m.height} number="below" />
      <SpaceMark value={m.gap} left={m.pad + m.icon} top={0} width={m.gap} height={m.height} number="below" />
      <SpaceMark value={m.pad} right={0} top={0} width={m.pad} height={m.height} number="below" />
    </Marked>
  );
};
