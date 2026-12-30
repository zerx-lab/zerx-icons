import { Button, ColorPickerPopover } from "@zerx-ui/solid";
import { createSignal, Show } from "solid-js";

export default function Removable() {
  const [color, setColor] = createSignal<string | null>("#6B97FF");

  return (
    <Show
      when={color()}
      fallback={
        <Button variant="ghost" style={{ border: "1px dashed var(--zx-border)" }} onClick={() => setColor("#6B97FF")}>
          + Add fill
        </Button>
      }
    >
      {(value) => (
        <ColorPickerPopover
          value={value()}
          onValueChange={setColor}
          triggerLabel="Fill"
          triggerShowRemove
          onTriggerRemove={() => setColor(null)}
        />
      )}
    </Show>
  );
}
