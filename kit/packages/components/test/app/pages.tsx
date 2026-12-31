// The pages that test/pages.py reads: the canvas's sample in a window of its own.
import { render } from "@rouge-kit/react";
import { PagesSample } from "../../src/pagesSample.canvas.tsx";

render(<PagesSample isPlaceTold />);
