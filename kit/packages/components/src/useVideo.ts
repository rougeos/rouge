// A video file that an app shows with `<Video>` (docs/video.md). The native part plays it: the picture
// goes into a surface and never through JavaScript, and nothing of GStreamer is loaded until the first
// file is opened.
import { useEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { loadHost } from "@rouge-kit/react/platform";

//
// Types.
//

interface VideoHost {
  videoOpen(source: string, path: string | Buffer, onNews: () => void): number;
  videoHear(id: number): VideoNow | null | undefined;
  videoPlay(id: number): void;
  videoPause(id: number): void;
  videoSeek(id: number, seconds: number): void;
  videoClose(id: number): void;
}

/** `unsupported`: no kind of video that may play here, or no player or decoder on this computer.
 *  `unreadable`: the file cannot be read or is broken, or the decoder ended in the middle. `busy`: the
 *  app's share of the system's decoder is in use, or the machine has no room for the pictures; once another
 *  video is closed, this one plays when it is opened anew (another file, or a new `key` on what calls `useVideo`). Nothing tries again by itself. */
export type VideoState = "opening" | "ready" | "ended" | "unsupported" | "unreadable" | "busy";

interface VideoNow {
  readonly state: VideoState;
  readonly isPlaying: boolean;
  readonly duration?: number;
  readonly position: number;
}

export interface VideoController extends VideoNow {
  /** The name of the surface that `<Video>` draws. */
  readonly source: string;
  /** From the end, it begins again. */
  play(): void;
  pause(): void;
  seek(seconds: number): void;
}

//
// Constants.
//

const OPENING: VideoNow & { readonly source: string } = { source: "", state: "opening", isPlaying: false, position: 0 };

let next = 1;

//
// Controller.
//

/** Opens `file`, the path that a launch or a drop gave, paused on its first picture. Another file, and
 *  the component's end, stop the sound and let the file go: so call it in what shows the video, inside
 *  its window. */
export const useVideo = controller(function useVideo(file: string | Buffer): VideoController {
  const [now, setNow] = useState(OPENING);
  const id = useRef(0);
  // A `Buffer` of the same bytes is the same file.
  const name = typeof file === "string" ? file : `bytes ${file.toString("hex")}`;

  useEffect(() => {
    const host = loadHost() as unknown as VideoHost;
    const source = `video-${process.pid}-${next++}`;
    let isClosed = false;
    const opened = host.videoOpen(source, file, () => {
      const heard = !isClosed && host.videoHear(opened);
      if (heard) {
        setNow({ ...heard, source });
      }
    });
    id.current = opened;
    setNow({ ...OPENING, source });
    return () => {
      isClosed = true;
      id.current = 0;
      host.videoClose(opened);
    };
  }, [name]);

  const host = () => loadHost() as unknown as VideoHost;

  return {
    ...now,
    play: () => host().videoPlay(id.current),
    pause: () => host().videoPause(id.current),
    seek: seconds => host().videoSeek(id.current, seconds),
  };
});
