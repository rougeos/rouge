// One part of a program that draws several: of the desktop's one program, the menu bar, the
// notifications, an overlay (docs/proposals/desktop-program.md, T809). It is where an error stops:
// a part that throws while it draws or in an effect is mounted again, and the others do not
// notice. One goes around each part, and holds all of its `<ShellSurface>`s.
//
// - The first failure mounts the part again in the same update, so its surface stays on screen.
// - After the next ones it is away for 1, 2, then 4 s. A surface that reserves space stays
//   meanwhile, with nothing in it: the windows do not move.
// - At the fifth within a minute it is left out, its space given back, until the program starts
//   again, or until `comesBackOn` asks for it: a part that the person asks for by a key (the
//   launcher, T972) is tried once more at each such key.
//
// Each failure is one line in the log. An error in a timer or a promise belongs to no part: in a
// program that has parts it is logged, and everything goes on (errors.ts).
//
// A class, as React lets nothing else catch an error of the tree under it.
import { Component, type ReactNode } from "react";
import { goOnAfterErrors } from "./errors.ts";
import { ReservedSurfaces, type ReservedSurface } from "./reservedSurfaces.ts";
import { log } from "./platform.ts";

//
// Constants.
//

/** Failures further apart than this are not counted together. */
const COUNTED_MS = 60_000;
/** How long the part is away after its first failure, its second, and so on; none left: it is
 *  left out. */
const AWAY_MS: readonly number[] = [0, 1_000, 2_000, 4_000];

//
// Props.
//

export interface PartProps {
  /** What the part is (`menu-bar`), unique in the program: its name in the log. */
  readonly name: string;
  readonly children: ReactNode;
  /** Called as the program starts with the way to have the part back: called while the part is away
   *  or left out, that mounts it at once. Returns the way to stop. */
  readonly comesBackOn?: (comeBack: () => void) => () => void;
}

interface PartState {
  readonly status: "mounted" | "away" | "leftOut";
  /** Which mounting of the part this is, from 1. */
  readonly attempt: number;
  /** The surfaces of the mounted part that reserve space. */
  readonly surfaces: Map<object, ReservedSurface>;
  /** What `surfaces` held when the part failed: kept, empty, while it is away. */
  readonly kept: readonly ReservedSurface[];
}

//
// Component.
//

export class Part extends Component<PartProps, PartState> {
  state: PartState = { status: "mounted", attempt: 1, surfaces: new Map(), kept: [] };

  private failures: readonly number[] = [];
  private failedAttempt = 0;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private stopListening: (() => void) | undefined;

  static getDerivedStateFromError(): Partial<PartState> {
    return { status: "away" };
  }

  static getDerivedStateFromProps(_props: PartProps, state: PartState): Partial<PartState> | null {
    // The failed part is still mounted as this first renders without it; once it is unmounted its
    // surfaces are gone from the map, and what was kept stays.
    return state.status === "away" && state.surfaces.size > 0 ? { kept: [...state.surfaces.values()] } : null;
  }

  componentDidMount() {
    goOnAfterErrors();
    this.stopListening = this.props.comesBackOn?.(() => {
      if (this.state.status !== "mounted") this.mountAgain();
    });
  }

  componentDidUpdate(_props: PartProps, before: PartState) {
    if (before.status === "away" && this.state.status === "mounted") this.setState({ kept: [] });
  }

  componentDidCatch(error: unknown) {
    const { attempt } = this.state;
    const line = { event: "part-failed", part: this.props.name, error: String((error as Error)?.stack ?? error) };
    if (attempt === this.failedAttempt) {
      // Another error of the same failure (two effects of one update).
      log(JSON.stringify(line));
      return;
    }
    this.failedAttempt = attempt;

    const now = performance.now();
    this.failures = [...this.failures.filter(at => now - at < COUNTED_MS), now];
    const away = AWAY_MS[this.failures.length - 1];
    log(JSON.stringify({ ...line, failures: this.failures.length, next: away === undefined ? "left out" : `mounted again in ${away} ms` }));

    if (away === undefined) this.setState({ status: "leftOut" });
    else if (away === 0) this.mountAgain();
    else this.timer = setTimeout(this.mountAgain, away);
  }

  componentWillUnmount() {
    this.stopListening?.();
    clearTimeout(this.timer);
  }

  private mountAgain = () => {
    clearTimeout(this.timer);
    this.setState(state => ({ status: "mounted", attempt: state.attempt + 1 }));
  };

  render() {
    const { status, surfaces, kept } = this.state;

    if (status === "leftOut") return null;
    if (status === "away") return kept.map(shell => <shell_surface key={shell.name} shell={{ ...shell, keyboard: "never", pointer: "none" }} />);
    return <ReservedSurfaces value={surfaces}>{this.props.children}</ReservedSurfaces>;
  }
}
