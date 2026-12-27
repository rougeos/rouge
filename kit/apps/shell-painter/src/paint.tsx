// What the desktop's painter paints for each piece the compositor asks (docs/painter.md): the app
// serves it (main.tsx), and the canvas shows it (WindowFramePieces.canvas.tsx), so that what is
// judged there is what the compositor gets.
import { painter, type PieceAnswer, type PieceRequest } from "@rouge-kit/react";
import type { ReactElement } from "react";
import { BarPiece } from "./barPiece.tsx";
import { ButtonPiece } from "./buttonPiece.tsx";
import { CornerMaskPiece } from "./cornerMaskPiece.tsx";
import { CursorPiece } from "./cursorPiece.tsx";
import { CURSORS } from "./cursorSet.ts";
import { ShadowPiece } from "./shadowPiece.tsx";
import { SpinnerPiece } from "./spinnerPiece.tsx";
import { TitlePiece } from "./titlePiece.tsx";

/** Past the token's reach, how much further a shadow's picture goes, in points. The reach is the
 *  offset and the blur, where 2% of the shadow is still left: cut there, it ends in a faint line. */
const FADE = 8;

/** How much of the window a shadow's picture holds inside each corner before it goes further out,
 *  in points: about one and a half times its blur (41 and 17). A smaller box casts a weaker shadow
 *  than a window does. */
const INSIDE = { active: 60, inactive: 26 };

/** The piece asked, or its answer with numbers (a shadow); throws for a piece not in this set. */
export function paint(request: PieceRequest): ReactElement | PieceAnswer {
  const { piece, isActive = true } = request;
  switch (piece) {
    case "barStart": return <BarPiece part="start" />;
    case "barMiddle": return <BarPiece part="middle" />;
    case "barEnd": return <BarPiece part="end" />;
    case "button": return <ButtonPiece button={request.button ?? "close"} look={request.look ?? "normal"} />;
    case "title": return <TitlePiece title={request.title ?? ""} isActive={isActive} />;
    case "cornerMask": return <CornerMaskPiece radius={request.radius ?? 0} />;
    case "shadow": {
      // The picture is a nine-slice around one stretched middle pixel: the corner is all but it,
      // on each side. The reach is at least the token's own (painter.shadowReach), whatever the size
      // asked: a compositor that asks for a picture too small to hold it gets a refusal, not a cut
      // shadow. Where the picture has room, the blur is given FADE more to end in (T832).
      const radius = request.radius ?? 0;
      const corner = Math.floor((request.pixelWidth - 1) / 2) / request.scale;
      const tokenReach = painter.shadowReach(<ShadowPiece isActive={isActive} radius={radius} reach={0} />, request.appearance);
      // Out to a whole pixel, so that the window's edge is between two pixels of the picture at a
      // fractional scale too: the line beside it is then sharp, and lies against the window.
      const room = corner - INSIDE[isActive ? "active" : "inactive"];
      const reach = Math.ceil(Math.max(tokenReach, Math.min(tokenReach + FADE, room)) * request.scale - 1e-6) / request.scale;
      return { element: <ShadowPiece isActive={isActive} radius={radius} reach={reach} />, corner, reach };
    }
    case "cursor": {
      // Our set's drawing of the name asked (T312), at the box asked; its hot spot from the set's
      // own data, in the box's points. The spinner cursors' turning disc is the spinner's sheet,
      // which the compositor lays over this picture.
      const name = request.cursor ?? "";
      if (!Object.hasOwn(CURSORS, name)) throw new Error(`not in this set: no cursor named ${JSON.stringify(name.slice(0, 40))}`);
      const drawing = CURSORS[name];
      const unit = request.width / drawing.width;
      return {
        element: <CursorPiece drawing={drawing} width={request.width} />,
        hotspot: { x: drawing.hotspot.x * unit, y: drawing.hotspot.y * unit },
      };
    }
    case "spinner": return <SpinnerPiece side={request.width} phases={request.phases ?? 116} columns={request.columns ?? 11} isOverWindow={request.isOverWindow ?? false} />;
  }
}
