import { Button, ColorPickerPopover } from "@zerx-ui/react";
import { useState } from "react";

export default function Removable() {
  const [color, setColor] = useState<string | null>("#6B97FF");

  if (color === null) {
    return (
      <Button variant="ghost" style={{ border: "1px dashed var(--zx-border)" }} onClick={() => setColor("#6B97FF")}>
        + Add fill
      </Button>
    );
  }
  return (
    <ColorPickerPopover
      value={color}
      onValueChange={setColor}
      triggerLabel="Fill"
      triggerShowRemove
      onTriggerRemove={() => setColor(null)}
    />
  );
}
