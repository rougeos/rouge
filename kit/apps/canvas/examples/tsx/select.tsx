import { useState } from "react";
import { Row, Select, Text } from "@rouge-kit/components";

const SIZES = [
  { value: "small", label: "Small" },
  { value: "medium", label: "Medium" },
  { value: "large", label: "Large" },
];

export function SizeSelect() {
  const [size, setSize] = useState("medium");
  return (
    <Row $gap="2">
      <Text>Size</Text>
      <Select label="Size" options={SIZES} value={size} onChange={setSize} />
    </Row>
  );
}
