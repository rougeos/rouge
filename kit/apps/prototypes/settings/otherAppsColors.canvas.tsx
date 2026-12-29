// The row for our colors in other makers' apps (T482): off, on, and under high contrast. The first one works.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { OtherAppsColors } from "./otherAppsColors.tsx";

//
// Style.
//

const Page = tiwi(Column)`
  w-[480px]
  gap-4
`;

//
// Component.
//

const States: FC = () => {
  const [isOn, setIsOn] = useState(false);

  return (
    <Page>
      <OtherAppsColors isOn={isOn} isHighContrast={false} onChange={setIsOn} />
      <OtherAppsColors isOn isHighContrast={false} onChange={() => {}} />
      <OtherAppsColors isOn isHighContrast onChange={() => {}} />
    </Page>
  );
};

//
// Entries.
//

export const Colors = entry("Appearance: colors in other apps", () => <States />, { group: "Prototypes/Settings", size: "content", padding: 24, background: "window" });
