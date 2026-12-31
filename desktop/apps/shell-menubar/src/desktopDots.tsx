// The desktops of the screen in the bar (T629), as in the prototype the owner tried
// (apps/prototypes/several-desktops): a dot for each, the one shown brighter. With one desktop there
// is nothing. A press on a dot goes there, anywhere over the bar's height (T2768): the first and last
// take the bar beside the row too. The keyboard has its own keys for it.
//
// The dots fade in and out, the row's and one dot's alike (T2756), with the standard set's motion;
// with Reduce Motion they fade where they are. They take their places at once, and the room they stand
// in never narrows: a row that goes has its place to fade in, against the status. (A box on the resize
// spring here had the status items' own widths, the clock's with them, settle over many seconds.)
import { useContext, useState, type FC } from "react";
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
  justify-end
  shrink-0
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
  const count = row?.all.length ?? 0;
  const [most, setMost] = useState(0);
  if (count > 1 && count > most) {
    setMost(count);
  }

  return (
    <Room role="none" style={{ h: height, min_w: most > 1 ? most * 12 + 10 : 0 }}>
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
