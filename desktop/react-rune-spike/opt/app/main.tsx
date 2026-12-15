// Entry of the optimisation round's bundle (opt/app/start.tsx): the proof's app unchanged, plus
// two heavier screens and start-up marks. The probe (opt/app/probe.ts) speaks the proof's
// protocol plus the ops "filter", "mode", "marks" and the component execution counter.
import { mark } from "./marks"; // first, so its mark is the start of the bundle's evaluation
import { start } from "./start";

mark("bundle-evaluated");
start();
