import { IconButton, Row, Tooltip } from "@rouge-kit/components";
import { share, star } from "@rouge-kit/icons";

export function Tooltips() {
  return (
    <Row $gap="2">
      <Tooltip label="Share">
        <IconButton icon={share} label="Share" />
      </Tooltip>
      <Tooltip label="Add to Favorites" shortcut="Mod+D" side="bottom">
        <IconButton icon={star} label="Add to Favorites" />
      </Tooltip>
    </Row>
  );
}
