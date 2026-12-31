// The recorded levels played back against one clock (T2911), for the canvas and the cost measure:
// each line at its own time, round and round.
import { useEffect, useState } from "react";
import { LENGTH, type Lines } from "./nowPlayingLevels.fixture.ts";

const SILENT: readonly number[] = [0, 0, 0, 0];

/** Where in the music it is, in milliseconds. */
export const place = () => performance.now() % LENGTH;

/** The last line at `at`, and how long until the next. */
function read(lines: Lines, at: number): { bands: readonly number[]; wait: number } {
  const next = lines.findIndex(line => line[0] > at);
  return {
    bands: lines[(next < 0 ? lines.length : next) - 1]?.[1] ?? SILENT,
    wait: (next < 0 ? LENGTH : (lines[next]?.[0] ?? LENGTH)) - at,
  };
}

export function useRecordedLevels(lines: Lines, isPlaying: boolean): readonly number[] {
  const [bands, setBands] = useState(() => read(lines, place()).bands);
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout>;
    const tell = () => {
      const now = read(lines, place());
      setBands(now.bands);
      timer = setTimeout(tell, Math.max(4, now.wait));
    };
    tell();
    return () => clearTimeout(timer);
  }, [lines]);
  return isPlaying ? bands : SILENT;
}
