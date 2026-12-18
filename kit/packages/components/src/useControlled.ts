// A value that is either controlled (`value` and `onChange`) or kept inside (`defaultValue`): the
// switch, the checkbox, the radio group, the segmented control and the slider.
import { useState } from "react";

export function useControlled<T>(value: T | undefined, defaultValue: T, onChange?: (v: T) => void): [T, (v: T) => void] {
  const [own, setOwn] = useState(defaultValue);
  const v = value === undefined ? own : value;
  return [v, (n: T) => { if (value === undefined) { setOwn(n); } onChange?.(n); }];
}
