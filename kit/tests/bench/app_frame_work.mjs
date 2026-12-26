// The processor's time for one frame of the renderer's frame log, ns in, ms out (app_frame.mjs).

/** The steps that are added up. */
export const WHOLE = ["commit", "paint", "upload", "record", "submit"];
/** Parts of commit: shown beside it and never added to it (a layout's text is in both of them too). */
export const PARTS = ["view", "layout", "text", "apply"];

export const workMs = frame => WHOLE.reduce((sum, step) => sum + (frame[step] ?? 0), 0) / 1e6;
