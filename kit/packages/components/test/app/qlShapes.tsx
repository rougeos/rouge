// A trial that never lands: the canvas's Quick Look entry in a window of its own (T102, T650).
import { render } from "@rouge-kit/react";
import { FlushBrowse, InsetBrowse } from "../../src/quickLook.canvas.tsx";

render((process.env.QL_LOOK === "inset" ? InsetBrowse : FlushBrowse).render());
