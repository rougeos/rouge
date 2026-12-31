// Where a table, a list or an icon grid with nothing in it shows its empty text or its
// `emptyContent`: centered in the control's room, inside the control, so that the control keeps its
// place for the keyboard and for a screen reader. A button in it that has the focus and goes, or is
// disabled, gives the focus to the control (FocusReturnContext). With `shouldBounce` the room is a
// scrolling area, as the rows are, so that a drag stretches it and springs it back
// (docs/scrolling.md, "Bounce when it fits").
import { useCallback, type FC, type ReactNode, type RefObject } from "react";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { FocusReturnContext } from "./usePressable.ts";

//
// Props.
//

interface EmptyContentProps {
  /** The control's own element, which takes its keys. */
  readonly holder: RefObject<HostNode | null>;
  readonly shouldBounce?: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

// Leave the role off so the empty text's accessible bounds follow it as it stretches (T2792).
const Scroller = tiwi.scroll`
  grow
  min-h-0
  w-full
  bounce-always-y
`;

const Layout = tiwi.view`
  grow
  items-center
  justify-center
`;

//
// Component.
//

export const EmptyContent: FC<EmptyContentProps> = props => {
  const { holder, shouldBounce, children } = props;
  const focusOnHolder = useCallback(() => {
    if (holder.current) {
      native.focus(holder.current);
    }
  }, [holder]);

  return (
    <FocusReturnContext.Provider value={focusOnHolder}>
      {shouldBounce ? (
        <Scroller>
          <Layout role="none">{children}</Layout>
        </Scroller>
      ) : (
        <Layout role="none">{children}</Layout>
      )}
    </FocusReturnContext.Provider>
  );
};
