// The pages of the launcher's grid: a dot a page, each in a 16 pt square that turns to its page. With
// one page there is an empty row of the same height, so that nothing moves as a second one comes.
import type { FC } from "react";
import { Pressable, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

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
  shrink-0
  h-4
`;

const Target = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  justify-center
  size-4
`;

const Dot = tiwi.view`
  size-2
  rounded-full
  bg-fill-4

  ${{
    current: `bg-inverse`,
  }}
`;

//
// Component.
//

export const PageDots: FC<PageDotsProps> = props => {
  const { page, count, testID, onPage } = props;

  return (
    <Layout role="group" aria-label={t`Pages`}>
      {count < 2 ? null : Array.from({ length: count }, (_, i) => {
        const number = i + 1;
        return (
          <Target key={i} label={t`Page ${number} of ${count}`} isSelected={i === page} isFocusable={false} testID={`${testID}-${number}`} onPress={() => onPage(i)}>
            <Dot role="none" $current={i === page} />
          </Target>
        );
      })}
    </Layout>
  );
};
