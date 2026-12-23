// The surfaces that reserve space in one part of a program (part.tsx), by a key of each: a
// `<ShellSurface>` puts itself there while it is mounted, so that the part can keep its space when
// it fails. None: the surface is in no part.
import { createContext } from "react";
import type { Intrinsics } from "./elements.ts";

/** A surface as it goes on the wire: its name, its place and its thickness. */
export type ReservedSurface = Intrinsics["shell_surface"]["shell"];

export const ReservedSurfaces = createContext<Map<object, ReservedSurface> | undefined>(undefined);
