// A moving picture drawn on the GPU by one of the framework's built-in scenes, in an element of
// ours: laid out, clipped and covered by the interface like any other. The scene is chosen by
// name and tuned by numbers by name (docs/scenes.md lists the scenes and what each reads). It
// takes no input and is not in the accessibility tree. Where there is no GPU, or only a software
// one, the scene draws a still picture of itself and costs nothing more.
import type { FC } from "react";
import type { CompiledStyle } from "./elements.ts";

//
// Props.
//

export interface SceneViewProps {
  /** The scene: `dust`. */
  readonly name: string;
  /** The scene's numbers, by name (docs/scenes.md); a number the scene does not read is ignored. */
  readonly params?: Readonly<Record<string, number>>;
  /** By default the scene fills its parent (`w-full h-full`): put it in a box of the size wanted. */
  readonly className?: string;
  /** Inline style, merged after `className` (the same properties). */
  readonly style?: CompiledStyle;
  readonly testID?: string;
}

//
// Component.
//

export const SceneView: FC<SceneViewProps> = props => {
  const { name, params, className, style, testID } = props;

  return <scene scene={name} params={params} role="none" testID={testID} className={className} style={{ w: "full", h: "full", ...style }} />;
};
