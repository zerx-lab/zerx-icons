import { signal, Text, View } from "nsh";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuTrigger,
  DropdownSeparator,
  DropdownSub,
  DropdownSubContent,
  DropdownSubTrigger,
  MenuItem,
} from "zerx-ui-nsh";

export default function Basic() {
  const bookmarks = signal(true);

  return (
    <View class="h-[408px] flex-row items-start justify-center">
      <ContextMenu>
        <ContextMenuTrigger>
          <View class="h-[180px] w-[320px] max-w-full items-center justify-center rounded-[12px] border border-dashed border-muted-foreground/20">
            <Text class="text-[13px] text-muted-foreground">Right-click here</Text>
          </View>
        </ContextMenuTrigger>
        <ContextMenuContent width={224}>
          <MenuItem value="back" label="Back" shortcut="mod+[" />
          <MenuItem value="forward" label="Forward" shortcut="mod+]" disabled />
          <MenuItem value="reload" label="Reload" shortcut="mod+r" />
          <DropdownSub>
            <DropdownSubTrigger value="more" label="More tools" />
            <DropdownSubContent>
              <MenuItem value="save" label="Save page as…" />
              <MenuItem value="shortcut" label="Create shortcut…" />
              <MenuItem value="devtools" label="Developer tools" />
            </DropdownSubContent>
          </DropdownSub>
          <DropdownSeparator />
          <MenuItem
            value="bookmarks"
            label="Show bookmarks"
            checked={bookmarks()}
            onSelect={() => bookmarks.update((on) => !on)}
          />
        </ContextMenuContent>
      </ContextMenu>
    </View>
  );
}
