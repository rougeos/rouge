// Two of the first demo app's pieces (kit/apps/demo), which tests/conformance/canvas-control.mjs
// opens to check the canvas's control interface: fixtures, hidden from the sidebar. The demo's
// own tokens are in the canvas's app.css; its accent is the design accent here.
import { entry, variants } from "@rouge-kit/canvas";
import { Button } from "../../demo/src/button";
import { Field } from "../../demo/src/field";

export const Buttons = entry("Demo button", () =>
  variants(
    { Plain: { variant: "plain" as const }, Primary: { variant: "primary" as const }, Danger: { variant: "danger" as const } },
    { Rest: {} as { isDisabled?: boolean }, Disabled: { isDisabled: true } },
    (row, column) => <Button label="Save" variant={row.variant} isDisabled={column.isDisabled} onPress={() => {}} />,
    { columnWidth: 120 },
  ), { group: "Lab/Fixtures", size: [480, 240], hidden: true });

export const FieldEntry = entry("Demo field", () =>
  variants(
    { Empty: { value: "" }, Filled: { value: "Write the view in TSX" } },
    undefined,
    (row) => <Field value={row.value} onChangeText={() => {}} placeholder="New task" className="w-64" />,
    { columnWidth: 280 },
  ), { group: "Lab/Fixtures", size: [440, 160], hidden: true });
