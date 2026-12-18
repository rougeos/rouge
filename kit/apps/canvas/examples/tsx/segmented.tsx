import { useState } from "react";
import { SegmentedControl } from "@rouge-kit/components";
import { columns3, layoutGrid, list } from "@rouge-kit/icons";

type Layout = "list" | "grid" | "columns";

export function LayoutPicker() {
  const [layout, setLayout] = useState<Layout>("list");
  return (
    <SegmentedControl
      label="Layout"
      value={layout}
      onChange={setLayout}
      options={[
        { value: "list", label: "List", icon: list },
        { value: "grid", label: "Grid", icon: layoutGrid },
        { value: "columns", label: "Columns", icon: columns3 },
      ]}
    />
  );
}
