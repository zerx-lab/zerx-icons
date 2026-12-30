import { computed, signal } from "nsh";
import { Button, ColorPickerPopover } from "zerx-ui-nsh";

export default function Removable() {
  const color = signal<string | null>("#6B97FF");
  // 只跟「有没有填充」走:颜色变化不能把弹层卸掉重建
  const filled = computed(() => color() !== null);

  return (
    <>
      {filled() ? (
        <ColorPickerPopover
          value={color() ?? "#6B97FF"}
          onValueChange={(event) => color.set(event.value)}
          triggerLabel="Fill"
          triggerShowRemove
          onTriggerRemove={() => color.set(null)}
        />
      ) : (
        <Button variant="ghost" class="border border-dashed border-border" onClick={() => color.set("#6B97FF")}>
          + Add fill
        </Button>
      )}
    </>
  );
}
