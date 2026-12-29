// The times that the clock's room is taken from (T2505). The figures of a font are not all as wide as
// each other, so the clock's width would change with the minute, and move every item before it.
import { formatTime } from "@rouge-kit/intl";

const FIGURE = /\p{Nd}/gu;

const figuresOf = (time: string): readonly string[] => time.match(FIGURE) ?? [];

/** Every way in which the day writes a time with as many figures as `time`, each with one figure in all
 *  its places, and that for each of the ten. The widest is the font's to say: it is the width of the
 *  widest of these. */
export function widestTimes(time: string): readonly string[] {
  // (Each hour, at a minute that brings all ten figures and no place of the minutes with one alone.)
  const day = Array.from({ length: 24 }, (_, hour) => formatTime(new Date(Date.UTC(2026, 0, 1, hour, (hour * 11) % 60)), "UTC"));
  const alike = day.filter((other) => figuresOf(other).length === figuresOf(time).length);
  // A place with the same figure all day keeps it: the first of ten, eleven and twelve o'clock.
  const isFixed = figuresOf(time).map((_, place) => new Set(alike.map((other) => figuresOf(other)[place])).size === 1);
  const filled = (other: string, figure: string): string => {
    let place = 0;
    return other.replace(FIGURE, (own) => (isFixed[place++] ? own : figure));
  };
  const figures = [...new Set(day.flatMap(figuresOf))];
  return [...new Set(alike.flatMap((other) => figures.map((figure) => filled(other, figure))))];
}
