// Pattern C (T545): the path of crumbs, the area first and the page last. Each crumb before the
// last is a way back to that page, in the secondary ink and pressable (the press fills it, as a
// borderless button's does); the last is the page's title, in the title's ink, and is not a
// button. There is no Back button: Command-[ goes one crumb up. A crumb is never cut below its
// name up to 160 pt (cut there with an ellipsis); when the path does not fit, the page's title is
// what gives its room, cut with an ellipsis.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Icon, Pressable, Row } from "@rouge-kit/components";
import { chevronRight } from "@rouge-kit/icons";
import { headerText, type HeaderLook } from "./headerLook.ts";
import { PageHeaderBar } from "./pageHeaderBar.tsx";
import { PageTitle } from "./pageTitle.tsx";

//
// Types.
//

export interface Crumb {
  readonly id: string;
  readonly title: string;
}

//
// Props.
//

interface PathHeaderProps {
  readonly look: HeaderLook;
  /** The pages that hold this one, the area first. */
  readonly ancestors: readonly Crumb[];
  readonly title: string;
  /** The page's own large title is in view, so the header draws none. */
  readonly isTitleInPage: boolean;
  readonly testID: string;
  /** A crumb was pressed: its place in the path, 0 for the area. */
  readonly onAncestor: (depth: number) => void;
}

//
// Style.
//

const Path = tiwi(Row)`
  items-center
  shrink
  gap-0.5
`;

// A crumb and the chevron after it: never narrower than its name, up to 160 pt.
const Step = tiwi(Row)`
  items-center
  shrink-0
  gap-0.5
`;

const CrumbButton = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  max-w-[160px]
  items-center
  min-h-6
  px-1.5
  rounded-md
  corner-continuous
  text-secondary
  active:bg-fill-3
  focus-visible:ring-2
  ring-focus-ring
`;

const CrumbText = tiwi.text`
  truncate
`;

const Separator = tiwi.view`
  shrink-0
  text-tertiary
`;

//
// Component.
//

export const PathHeader: FC<PathHeaderProps> = props => {
  const { look, ancestors, title, isTitleInPage, testID, onAncestor } = props;

  const { size, lh } = headerText(look);

  return (
    <PageHeaderBar look={look} isStartPlain={false} testID={testID}>
      <Path role="navigation" aria-label={title} testID={`${testID}-path`}>
        {ancestors.map((crumb, depth) => (
          <Step key={crumb.id} role="none">
            <CrumbButton label={crumb.title} style={{ size, lh }} testID={`${testID}-crumb-${depth}`} onPress={() => onAncestor(depth)}>
              <CrumbText>{crumb.title}</CrumbText>
            </CrumbButton>
            <Separator role="none"><Icon icon={chevronRight} size={12} /></Separator>
          </Step>
        ))}
        <PageTitle look={look} title={title} isTitleInPage={isTitleInPage} align="start" testID={`${testID}-title`} />
      </Path>
    </PageHeaderBar>
  );
};
