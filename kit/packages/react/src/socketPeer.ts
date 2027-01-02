// Who holds the other end of a Unix socket, as the system says it and never as the peer does (T2884):
// for the desktop's parts and the apps we ship, which say things to each other that no other program
// of the person's is to hear or to make up. The native part reads the peer's process and its control
// group: the same user, in no sandbox, and in the expected group (crates/core/src/launch.rs, `is_peer`);
// of the desktop also its parent, which is the compositor. It is no for anything that cannot be told, off Linux,
// and with an older native module.
//
// It tells a sandbox and another program from the one expected. Of an app, it does not tell a program
// of the person's, outside a sandbox, that has put itself into that app's group. Of the desktop, it
// does not tell the compositor's other children, which are the system's own.
//
// The compositor is the one that was there as this process started: the launcher has it read before any
// of the app's code, by a connection beside the one the app then draws through, and it is not read again.
// So what is left is a swap between those two connections at the start. A process that the launcher did
// not start has none read, and `desktopPeer` says no there.
import type { Socket } from "node:net";
import { loadHost } from "./platform.ts";

export type PeerCheck = (socket: Socket) => boolean;

/** Node does not offer a socket's descriptor: this takes it from inside, as serviceCall.ts does. */
const descriptorOf = (socket: Socket): number | undefined => (socket as Socket & { readonly _handle?: { readonly fd?: number } })._handle?.fd;

const check = (app: string | undefined): PeerCheck => socket => {
  const fd = descriptorOf(socket);
  return fd !== undefined && fd >= 0 && loadHost().isSocketPeer?.(fd, app) === true;
};

/** The desktop: its one program, which the compositor starts. */
export const desktopPeer: PeerCheck = check(undefined);

/** The image's app of this id, in its own unit. */
export const appPeer = (app: string): PeerCheck => check(app);
