// The app grid's page indicator (T204): a dot a page, the current one in the primary ink, the
// others in the tertiary, 8 pt apart, each in a 16 pt press area that turns to its page (as
// Launchpad's and GNOME's do). With one page, an empty row of the same height. The dots are not Tab stops: Page Up and Page
// Down turn pages from the grid, and assistive technology presses a dot by its name.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { strings } from "./strings.ts";

//
// Props.
//

interface PageDotsProps {
  readonly page: number;
  readonly count: number;
  readonly testID: string;
  readonly onPage: (page: number) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  justify-center
  h-4
`;

const Hit = tiwi.view`
  flex
  items-center
  justify-center
  size-4
`;

const Dot = tiwi.view`
  size-2
  rounded-full

  ${{
    look: {
      on: `bg-inverse`,
      off: `bg-fill-4`,
    },
  }}
`;

//
// Component.
//

export const PageDots: FC<PageDotsProps> = props => {
  const { page, count, testID, onPage } = props;

  return (
    <Layout role="group" aria-label={strings.pages} testID={testID}>
      {count < 2 ? null : Array.from({ length: count }, (_, i) => (
        <Hit
          key={i}
          role="button"
          aria-label={strings.page(i + 1, count)}
          aria-selected={i === page}
          focusable={false}
          testID={`${testID}-${i + 1}`}
          onPress={() => onPage(i)}
        >
          <Dot role="none" $look={i === page ? "on" : "off"} />
        </Hit>
      ))}
    </Layout>
  );
};
