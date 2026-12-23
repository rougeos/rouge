// The window resize areas to try and tune (T448, resize-areas/resizeAreas.tsx) under test
// (test/resize_areas.py): the entry's page as the canvas shows it, in a window of its own.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { ResizeAreas } from "../../resize-areas/resizeAreas.tsx";

//
// Style.
//

const Stage = tiwi.view`
  w-full
  h-full
  p-6
`;

//
// Component.
//

const App: FC = () => (
  <Stage>
    <ResizeAreas testID="resize-areas" />
  </Stage>
);

render(<App />);
