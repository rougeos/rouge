// A segmented control whose labels cross-fade, for its check (../tabs-clip.check.mjs; T372): pressing
// Change gives it other options, once narrower and once much wider, with a long word.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, SegmentedControl } from "@rouge-kit/components";

//
// Constants.
//

const THREE = [{ value: "usage", label: "Usage" }, { value: "health", label: "Health" }, { value: "sleep", label: "Sleep" }];
const LONG = [{ value: "theme", label: "Theme" }, { value: "long", label: "Internationalization and Accessibility" }];

//
// Props.
//

interface TabsProps {
  readonly isWideFirst: boolean;
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-col
  items-center
  gap-4
  w-[520px]
  py-4
  bg-window-content
`;

// The row the control is centered in, as a page's bar of tabs is.
const Bar = tiwi.view`
  flex
  flex-row
  justify-center
  w-full
`;

//
// Component.
//

const Tabs: FC<TabsProps> = props => {
  const { isWideFirst } = props;
  const [isWide, setIsWide] = useState(isWideFirst);
  return (
    <Layout>
      <Bar>
        <SegmentedControl isCrossFading label="Pages" options={isWide ? LONG : THREE} value={isWide ? "theme" : "usage"} testID="tabs" />
      </Bar>
      <Button testID="change" onPress={() => setIsWide(!isWide)}>Change</Button>
    </Layout>
  );
};

//
// Entries.
//

export const Growing = entry("Growing", () => <Tabs isWideFirst={false} />, { group: "Film", size: "content", padding: 0 });

export const Shrinking = entry("Shrinking", () => <Tabs isWideFirst />, { group: "Film", size: "content", padding: 0 });
