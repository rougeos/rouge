// The screens as they stand beside each other, to scale, each dragged to where it stands on the desk
// (T372, T985). While one is dragged, an outline shows where it will land: beside another screen, lined
// up with it when near, never over one. The one being set is ringed. A press alone chooses it. The same
// can be said in words, for those who do not drag: the screen's Position (screenRows.tsx).
import { useRef, useState, type FC } from "react";
import type { DragEvent, HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Draggable } from "@rouge-kit/components";
import type { Point } from "./arrangement.ts";
import { ScreenPicture } from "./screenPicture.tsx";
import { strings } from "./strings.ts";
import { useRowWidth } from "./useRowWidth.ts";
import type { ScreensController } from "./useScreens.ts";

//
// Constants.
//

const RING = 3;

//
// Props.
//

interface ScreenStageProps {
  readonly screens: ScreensController;
  readonly shownId: string | undefined;
  readonly height: number;
  readonly wallpaper: string;
  readonly accent: string;
  readonly isDark: boolean | undefined;
  readonly hasBarsEverywhere: boolean;
  readonly testID: string;
  readonly onShow: ((id: string) => void) | undefined;
}

//
// Style.
//

const Stage = tiwi.view`
  relative
  w-full
  rounded-lg
  corner-continuous
  bg-fill-2
  overflow-hidden
`;

const Landing = tiwi.view`
  absolute
  border-2
  border-line-3
  bg-fill-2
  corner-continuous
`;

const Screen = tiwi(Draggable)`
  corner-continuous
  border-[3px]
  border-transparent

  ${{
    shown: "border-accent",
  }}
`;

const Name = tiwi.view`
  absolute
  flex
  items-center
  justify-center
`;

const Tag = tiwi.view`
  px-1.5
  py-0.5
  rounded-lg
  bg-[#000000A0]
`;

const TagText = tiwi.text`
  text-[11px]
  leading-[14px]
  font-medium
  text-white
  text-center
  line-clamp-2
`;

//
// Component.
//

export const ScreenStage: FC<ScreenStageProps> = props => {
  const { screens: { screens, boxes, mainId, landingOf, move }, shownId, height, wallpaper, accent, isDark, hasBarsEverywhere, testID, onShow } = props;
  const stage = useRef<HostNode>(null);
  const width = useRowWidth(stage);
  // Never taller than its width asks for: in a small window the rest of the page is in sight sooner.
  const h = Math.min(height, Math.round(width * 0.45));
  const [held, setHeld] = useState<{ readonly id: string; readonly place: readonly [number, number] }>();

  // All of them, in the middle, with room around them to drag one to any side: above and below, enough
  // of the tallest to see where it lands.
  const left = Math.min(...boxes.map((b) => b.x)), top = Math.min(...boxes.map((b) => b.y));
  const across = Math.max(...boxes.map((b) => b.x + b.w)) - left, down = Math.max(...boxes.map((b) => b.y + b.h)) - top;
  const room = 0.6 * Math.max(...boxes.map((b) => Math.min(b.w, b.h)));
  const k = Math.min((width - 80) / across, (h - 16) / (down + room));
  const start = { x: (width - across * k) / 2 - left * k, y: (h - down * k) / 2 - top * k };
  const toPoints = ([x, y]: readonly [number, number]): Point => ({ x: Math.round((x + RING - start.x) / k), y: Math.round((y + RING - start.y) / k) });

  const onDrag = (id: string) => (e: DragEvent) => {
    if (e.phase === "down") {
      onShow?.(id);
    } else if (e.phase === "move") {
      setHeld({ id, place: e.placed });
    } else {
      setHeld(undefined);
      if (held != null && !e.isCanceled) {
        move(id, toPoints(e.placed));
      }
    }
  };

  const heldBox = held != null ? boxes.find((b) => b.id === held.id) : undefined;
  const lands = held != null ? landingOf(held.id, toPoints(held.place)) : undefined;

  return (
    <Stage ref={stage} role="group" aria-label={strings.arrangement} testID={testID} style={{ h }}>
      {heldBox != null && lands != null ? (
        <Landing role="none" testID={`${testID}-landing`} style={{ abs: [start.x + lands.x * k, start.y + lands.y * k], w: heldBox.w * k, h: heldBox.h * k, radius: Math.max(3, heldBox.w * k * 0.03) }} />
      ) : null}
      {screens.map((s, i) => {
        const b = boxes[i]!;
        const w = b.w * k - 1, tall = b.h * k - 1;
        const at = held?.id === s.id ? held.place : [start.x + b.x * k - RING, start.y + b.y * k - RING] as const;
        return (
          <Screen key={s.id} label={s.name} role="group" place={at} $shown={onShow != null && s.id === shownId} testID={`${testID}-${s.id}`} onDrag={onDrag(s.id)}
            style={{ w: w + 2 * RING, h: tall + 2 * RING, radius: Math.max(3, w * 0.03) + RING }}>
            <ScreenPicture w={w} h={tall} points={b.w} wallpaper={wallpaper} accent={accent} isDark={isDark} hasBars={hasBarsEverywhere || s.id === mainId} />
            <Name role="none" style={{ abs: [0, 0], w, h: tall }}><Tag role="none" style={{ max_w: w - 8 }}><TagText>{s.name}</TagText></Tag></Name>
          </Screen>
        );
      })}
    </Stage>
  );
};
