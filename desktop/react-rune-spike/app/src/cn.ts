// The usual `cn` helper. Inside `className`, calls to it are compiled away by tailwind-rune;
// this implementation only runs if one is called elsewhere.
import { clsx, type ClassValue } from "clsx";
export const cn = (...v: ClassValue[]) => clsx(v);
