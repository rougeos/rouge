// Frame and commit hooks, used to time "change to frame on screen" the way the React-on-Blitz
// proof did: a React commit is counted through <Profiler>, a frame through the window's
// GdkFrameClock "after-paint" signal.
import type * as Gtk from "@gtkx/gi/gtk";

export interface FrameInfo {
    seq: number; // commit sequence number painted by this frame (last commit before it)
    at: number; // Date.now() at after-paint
}

let commitSeq = 0;
const commitListeners = new Set<(seq: number) => void>();
const frameListeners = new Set<(f: FrameInfo) => void>();
let hooked: Gtk.Window | null = null;

export function noteCommit() {
    commitSeq++;
    for (const l of commitListeners) l(commitSeq);
}

export function onCommit(cb: (seq: number) => void) {
    commitListeners.add(cb);
    return () => commitListeners.delete(cb);
}

export function onFrame(cb: (f: FrameInfo) => void) {
    frameListeners.add(cb);
    return () => frameListeners.delete(cb);
}

/** Hook the window's frame clock once it is realized. Safe to call on every render. */
export function watchWindow(win: Gtk.Window | null) {
    if (!win || hooked === win) return;
    const clock = win.getFrameClock();
    if (!clock) {
        // Not realized yet: try again when it is.
        win.connect("realize", () => watchWindow(win));
        return;
    }
    hooked = win;
    clock.connect("after-paint", () => {
        const f = { seq: commitSeq, at: Date.now() };
        for (const l of frameListeners) l(f);
    });
}

/** Resolve on the first frame painted after the next commit. */
export function frameAfterNextCommit(): Promise<FrameInfo> {
    return new Promise((resolve) => {
        let target = Infinity;
        const offC = onCommit((seq) => {
            if (target === Infinity) target = seq;
        });
        const offF = onFrame((f) => {
            if (f.seq >= target) {
                offC();
                offF();
                resolve(f);
            }
        });
    });
}
