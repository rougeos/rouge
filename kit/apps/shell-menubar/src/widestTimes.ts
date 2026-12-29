// The times that the clock's room is taken from (T2505). The figures of a font are not all as wide as
// each other, so the clock's width would change with the minute, and move every item before it.
import { formatTime } from "@rouge-kit/intl";

const FIGURE = /\p{Nd}/gu;

const figuresOf = (time: string): readonly string[] => time.match(FIGURE) ?? [];

/** Every way in which the day writes a time with as many figures as `time`, each with one figure in all
 *  its places, and that for each of the ten. The widest is the font's to say: it is the width of the
 *  widest of these. */
export function widestTimes(time: string): readonly string[] {
  const written = (hour: number, minute: number): string => formatTime(new Date(Date.UTC(2026, 0, 1, hour, minute)), "UTC");
  const ways = Array.from({ length: 24 }, (_, hour) => written(hour, 0)).filter((way) => figuresOf(way).length === figuresOf(time).length);
  // (The minutes from 0 to 9 have all ten, in whatever figures the language writes.)
  const figures = new Set(Array.from({ length: 10 }, (_, minute) => figuresOf(written(0, minute))).flat());
  return [...new Set(ways.flatMap((way) => [...figures].map((figure) => way.replace(FIGURE, figure))))];
}
