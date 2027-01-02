// An environment's icon (environmentIcon.tsx) in its eight colors and with none, at its three sizes,
// each beside the name a person reads for the color, in light and dark.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { EnvironmentIcon } from "./environmentIcon.tsx";
import { environmentColorName } from "./environmentColorName.ts";
import { Row } from "./row.tsx";

//
// Constants.
//

const COLORS = ["red", "orange", "yellow", "green", "teal", "blue", "purple", "pink", undefined] as const;

//
// Style.
//

const Sheet = tiwi(Column)`
  gap-2
  p-4
  bg-surface-1
`;

const Line = tiwi(Row)`
  items-center
  gap-3
`;

const Name = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

const Demo: FC = () => (
  <Sheet>
    {COLORS.map(color => (
      <Line key={color ?? "none"}>
        <EnvironmentIcon color={color} size="small" label={undefined} />
        <EnvironmentIcon color={color} size="medium" label={undefined} />
        <EnvironmentIcon color={color} size="large" label={undefined} />
        <Name>{environmentColorName(color)}</Name>
      </Line>
    ))}
  </Sheet>
);

export const EnvironmentIcons = entry("Environment icon", () => <Demo />, { group: "Components/Icon", size: [280, 500] });
