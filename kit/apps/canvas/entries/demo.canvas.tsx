// Two of the first demo app's pieces (kit/apps/demo), which tests/conformance/canvas-control.mjs
// opens to check the canvas's control interface. The demo's own tokens are in the canvas's
// app.css; its accent is the design accent here.
import { entry, variants } from "@rouge-kit/canvas";
import { Button, Field } from "../../demo/src/ui";

export const Buttons = entry("Button", () =>
  variants(
    { Plain: { variant: "plain" as const }, Primary: { variant: "primary" as const }, Danger: { variant: "danger" as const } },
    { Rest: {}, Disabled: { disabled: true } },
    (row, column) => <Button label="Save" {...row} {...column} onPress={() => {}} />,
    { columnWidth: 120 },
  ), { group: "Demo/Components", size: [480, 240] });

export const FieldEntry = entry("Field", () =>
  variants(
    { Empty: { value: "" }, Filled: { value: "Write the view in TSX" } },
    undefined,
    (row) => <Field value={row.value} onChangeText={() => {}} placeholder="New task" className="w-64" />,
    { columnWidth: 280 },
  ), { group: "Demo/Components", size: [440, 160] });
