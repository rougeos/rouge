// The desktops of the screen in the bar (T629), as in the prototype the owner tried
// (apps/prototypes/several-desktops): a dot for each, the one shown brighter. With one desktop there
// is nothing. A press on a dot goes there, anywhere over the bar's height (T2768): the first and last
// take the bar beside the row too. The keyboard has its own keys for it.
//
// The dots fade in and out, the row's and one dot's alike, and those that stay slide to their places
// (T2756), with the standard set's motion; with Reduce Motion they fade where they land. The room is a
// box that stays and takes its new width on the spring, carrying what is in it; what comes and goes in
// it has the entrance and the exit (docs/motion.md, "One spring per element").
import { useContext, type FC } from "react";
import { Pressable, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { BarHeightContext } from "./barShape.ts";
import { useDesktops } from "./useDesktops.ts";

//
// Style.
//

const Room = tiwi(Row)`
  items-center
  shrink-0
  motion-resize
`;

const Layout = tiwi(Row)`
  items-center
  enter-standard
  exit-standard
`;

const DotPress = tiwi(Pressable)`
  flex
  items-center
  justify-center
  w-3
  enter-standard
  exit-standard

  ${{
    first: `
      w-4
      ps-1
    `,
    last: `
      w-[18px]
      pe-1.5
    `,
  }}
`;

const Dot = tiwi.view`
  size-1.5
  rounded-full
  bg-white/30
  motion-state

  ${{
    inSight: "bg-white",
  }}
`;

//
// Component.
//

export const DesktopDots: FC = () => {
  const { row, go } = useDesktops();
  const height = useContext(BarHeightContext);

  return (
    <Room role="none" style={{ h: height }}>
      {row === undefined || row.all.length < 2 ? undefined : (
        <Layout role="group" aria-label={t`Desktops`} testID="menu-bar-desktops">
          {row.all.map((desktop, i) => {
            const number = i + 1;
            return (
              <DotPress
                key={desktop}
                $first={i === 0}
                $last={number === row.all.length}
                label={t`Desktop ${number}`}
                isSelected={desktop === row.inSight}
                isFocusable={false}
                style={{ h: height }}
                testID={`menu-bar-desktop-${number}`}
                onPress={() => go(desktop)}
              >
                <Dot role="none" $inSight={desktop === row.inSight} />
              </DotPress>
            );
          })}
        </Layout>
      )}
    </Room>
  );
};
