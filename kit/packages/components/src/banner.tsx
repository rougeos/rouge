// A banner inside an app's window (T2784; design B, the owner, 2026-12-30: "Floating banner at the
// bottom is good."): a warning that a change is not saved, or changed elsewhere, with the one thing
// to do about it. It floats over the lower edge of the content it is around, on the window's
// material, and is there for as long as the app gives it words.
//
//   <Banner message={hasFailed ? t`Not saved. Your text is still here.` : undefined}
//     actionLabel={t`Try Again`} onAction={retry}>
//     <List label={t`Notes`} items={notes} />
//   </Banner>
//
// What scrolls inside keeps as much room after its end as the banner takes, so that the last line
// can be scrolled clear of it, and its scroll bar ends above it: a `List`, `Table`, `IconGrid`,
// `Sidebar`, `VirtualList` or `DocumentEditor` by itself, any other
// scroll area as a `BannerScroll` (`const Writing = tiwi(BannerScroll)`…``). At its end, an area
// stays there as the banner comes. The app gives no height.
import { useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { triangleAlert } from "@rouge-kit/icons";
import type { Text } from "@rouge-kit/intl";
import { useViewSize, type CompiledStyle, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { BannerRoom, useBannerRoom } from "./banner-context.ts";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { OnMaterial } from "./material-context.ts";
import { Row } from "./row.tsx";

//
// Constants.
//

/** How long the room is held, when the banner goes or gets shorter, while what is at its end glides
 *  to where it will be: a little longer than that glide. Nothing is animated by it. */
const HELD_MS = 500;

//
// Props.
//

export interface BannerProps {
  /** What happened and what is safe, in one or two short sentences. No banner while undefined. */
  readonly message: Text | undefined;
  /** The one thing to do about it: "Try Again". */
  readonly actionLabel: Text;
  /** In a light window, a warm ground under the words. For the choice in T2784's design round. */
  readonly isTinted?: boolean;
  readonly testID?: string;
  /** The content it floats over, in a column. */
  readonly children?: ReactNode;
  readonly onAction: () => void;
}

export interface BannerScrollProps {
  /** Its look, given by `tiwi(BannerScroll)`. */
  readonly className?: string;
  readonly style?: CompiledStyle;
  /** It scrolls sideways and not down, as around a table wider than its pane: its bar stays
   *  above the banner, and what scrolls down inside it keeps the room by itself. */
  readonly isSideways?: boolean;
  readonly testID?: string;
  readonly children?: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  relative
  flex-1
  min-h-0
`;

// Over the content's lower edge, as wide as what it says. Its padding is the banner's margins, and
// its height the room that what scrolls under it keeps.
const Float = tiwi(Column)`
  absolute
  start-0
  end-0
  bottom-0
  items-center
  p-3
  enter-standard-blur
  exit-standard-blur
`;

const Card = tiwi(Row)`
  max-w-full
  bg-material
  backdrop-material
  ring-[0.5px]
  ring-line-2
  shadow-menu
  rounded-xl
  corner-continuous
`;

const Content = tiwi(Row)`
  min-w-0
  shrink
  items-center
  gap-2
  ps-3
  pe-1.5
  py-1.5
  rounded-xl
  corner-continuous

  ${{
    tinted: `
      bg-notice-line
      dark:bg-transparent
    `,
  }}
`;

// Brighter in light than the warning ink, which reads as brown there.
const Sign = tiwi.view`
  shrink-0
  text-notice-text
  dark:text-warning
`;

const Message = tiwi.text`
  min-w-0
  shrink
  text-sm
  text-primary
  whitespace-normal
`;

// The component's own `className` comes after these.
const Scroller = tiwi.scroll`
  min-h-0
`;

//
// Component.
//

export const Banner: FC<BannerProps> = props => {
  const { message, actionLabel, isTinted, testID, children, onAction } = props;
  const float = useRef<HostNode>(null);
  const size = useViewSize(float);
  const wanted = message === undefined ? 0 : size?.height ?? 0;
  // More room is taken at once; less only after the content has glided to its new place, or it
  // would move there in one frame.
  const [held, setHeld] = useState(wanted);
  const room = Math.max(held, wanted);
  if (room !== held) {
    setHeld(room);
  }
  useEffect(() => {
    if (wanted >= held) {
      return;
    }
    const timer = setTimeout(() => setHeld(wanted), HELD_MS);
    return () => clearTimeout(timer);
  }, [wanted, held]);

  return (
    <Layout role="none">
      <BannerRoom.Provider value={{ room, next: wanted < room ? wanted : undefined }}>{children}</BannerRoom.Provider>
      {message === undefined ? undefined : (
        <Float ref={float} role="none">
          <Card role="status" aria-label={message} testID={testID}>
            <Content role="none" $tinted={isTinted}>
              <Sign role="none">
                <Icon icon={triangleAlert} size={16} />
              </Sign>
              <Message>{message}</Message>
              <OnMaterial.Provider value>
                <Button variant="light" testID={testID && `${testID}-action`} onPress={onAction}>{actionLabel}</Button>
              </OnMaterial.Provider>
            </Content>
          </Card>
        </Float>
      )}
    </Layout>
  );
};

/** A scroll area under a `Banner`: it keeps the banner's room after its end. */
export const BannerScroll: FC<BannerScrollProps> = props => {
  const { className, style, isSideways = false, testID, children } = props;
  const room = useBannerRoom();

  return (
    <Scroller className={className} style={style} testID={testID} horizontal={isSideways} vertical={!isSideways} endRoom={room?.room} endRoomNext={room?.next}>
      <BannerRoom.Provider value={isSideways ? room : undefined}>{children}</BannerRoom.Provider>
    </Scroller>
  );
};
