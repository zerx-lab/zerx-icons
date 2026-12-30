import { signal, View } from "nsh";
import { Button, Input, KbdGroup, KeyboardShortcut, Typography } from "zerx-ui-nsh";

const SAVE = "mod+s";

export default function Listen() {
  const saved = signal(0);
  const save = () => saved.update((count) => count + 1);
  const message = () => {
    const count = saved();
    return count === 0 ? "Nothing saved yet" : `Saved ${count} ${count === 1 ? "time" : "times"}`;
  };

  return (
    <KeyboardShortcut shortcut={SAVE} onShortcut={save}>
      <View class="items-center gap-3">
        <View class="flex-row gap-2">
          <View class="w-48">
            <Input ariaLabel="Title" defaultValue="Weekly notes" />
          </View>
          <Button variant="secondary" trailingIcon={<KbdGroup keys={SAVE} />} onClick={save}>
            Save
          </Button>
        </View>
        <Typography muted text={message()} />
      </View>
    </KeyboardShortcut>
  );
}
