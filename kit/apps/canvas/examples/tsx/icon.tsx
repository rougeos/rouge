import { Icon, Row } from "@rouge-kit/components";
import { folder, star } from "@rouge-kit/icons";

export function Icons() {
  return (
    <Row $gap="3">
      <Icon icon={folder} />
      <Icon icon={folder} filled className="text-accent" />
      <Icon icon={star} size={24} stroke={1.5} label="Favorite" />
    </Row>
  );
}
