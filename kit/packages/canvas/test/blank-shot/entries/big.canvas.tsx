import { entry } from "@rouge-kit/canvas";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
/** Hills under a sky, under a grid of squares of 80 points. */
const landscape = (width: number, height: number) => {
  const squares = [];
  for (let y = 0; y < height; y += 80) {
    for (let x = 0; x < width; x += 80) {
      squares.push(`<rect x="${x}" y="${y}" width="80" height="80" fill="none" stroke="#fff" stroke-opacity=".35"/><circle cx="${x + 40}" cy="${y + 40}" r="3" fill="#fff"/>`);
    }
  }
  const hill = (top: number, color: string) =>
    `<path d="M0 ${height * top} C ${width * 0.25} ${height * (top - 0.2)} ${width * 0.4} ${height * (top + 0.15)} ${width * 0.6} ${height * top} S ${width * 0.9} ${height * (top - 0.15)} ${width} ${height * (top + 0.05)} V ${height} H 0 Z" fill="${color}"/>`;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}"><defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2b4c7e"/><stop offset="1" stop-color="#f0a868"/></linearGradient></defs><rect width="${width}" height="${height}" fill="url(#sky)"/><circle cx="${width * 0.72}" cy="${height * 0.34}" r="${height * 0.08}" fill="#ffe2a8"/>${hill(0.55, "#5b6f8f")}${hill(0.68, "#3f5b5e")}${hill(0.82, "#23403a")}${squares.join("")}</svg>`;
  return { width, height, source: { bytes: new TextEncoder().encode(svg) } };
};



const LARGE = landscape(1440, 960);
const Box = tiwi.view`w-[728px] h-[486px] bg-fill-2 overflow-hidden`;
const Area = tiwi.scroll`w-full h-full`;
const Big = tiwi.view`w-[1440px] h-[960px] shrink-0`;
const Mid = tiwi.view`w-[1000px] h-[667px] shrink-0`;
const Picture = tiwi(Image)`w-full h-full`;
const g = { group: "Control", size: "content" } as const;
const pic = <Picture source={LARGE.source} label="Hills" />;
export const Q1 = entry("Q1 large, clipped, no zoom", () => <Box><Big>{pic}</Big></Box>, g);
export const Q2 = entry("Q2 large, scrolled, no zoom", () => <Box><Area horizontal vertical panning="free"><Big>{pic}</Big></Area></Box>, g);
export const Q3 = entry("Q3 middle, clipped, no zoom", () => <Box><Mid>{pic}</Mid></Box>, g);
