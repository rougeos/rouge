// Where a table, a list or an icon grid with nothing in it shows its `emptyContent`: centered in the
// control's room, inside the control, so that the control keeps its place for the keyboard and for a
// screen reader. A button in it that has the focus and goes, or is disabled, gives the focus to the
// control (FocusReturnContext).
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
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi.view`
  grow
  items-center
  justify-center
`;

//
// Component.
//

export const EmptyContent: FC<EmptyContentProps> = props => {
  const { holder, children } = props;
  const focusOnHolder = useCallback(() => {
    if (holder.current) {
      native.focus(holder.current);
    }
  }, [holder]);

  return (
    <FocusReturnContext.Provider value={focusOnHolder}>
      <Layout role="none">{children}</Layout>
    </FocusReturnContext.Provider>
  );
};
