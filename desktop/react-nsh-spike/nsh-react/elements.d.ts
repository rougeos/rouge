// The intrinsic elements: Native Shell's own host tags, under their own names (`Tag::from_name`).
// Props pass through to Native Shell unchanged (`class`, `style`, `testID`, `role`, `onPress`,
// `onChange`, `value`, ...); `className` is accepted as `class`.
import type { Key, ReactNode, Ref } from "react";

interface NshProps {
  key?: Key | null;
  ref?: Ref<unknown>;
  children?: ReactNode;
  class?: string;
  className?: string;
  style?: Record<string, unknown>;
  testID?: string;
  role?: string;
  accessibilityLabel?: string;
  onPress?: (e: unknown) => void;
  [prop: string]: unknown;
}
interface InputProps extends NshProps {
  value?: string;
  placeholder?: string;
  onChange?: (e: { text: string }) => void;
  onSubmit?: (e: { text: string }) => void;
}

declare module "react" {
  namespace JSX {
    interface IntrinsicElements {
      view: NshProps;
      text: NshProps;
      input: InputProps;
      scroll: NshProps;
      image: NshProps & { src?: string };
      /** A Native Shell component (an `nsh/base` control, ...) with its props; no children yet. */
      nsh: { component: (props: any) => unknown; [prop: string]: unknown };
      /** Native Shell's recycling list; each visible row is rendered by React (`renderItem`). */
      nshlist: NshProps & { data: unknown[]; renderItem: (item: any, index: number) => ReactNode; keyExtractor?: (item: any) => string; estimatedItemSize?: number };
    }
  }
}
