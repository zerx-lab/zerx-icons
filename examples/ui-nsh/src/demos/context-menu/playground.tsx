import { Text, View } from "nsh";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuTrigger,
  DropdownSeparator,
  MenuItem,
} from "zerx-ui-nsh";

interface Props {
  disabled?: boolean;
}

export default function Playground(props: Props) {
  return (
    <View class="h-[408px] flex-row items-start justify-center">
      <ContextMenu disabled={props.disabled ?? false}>
        <ContextMenuTrigger>
          <View class="h-[180px] w-[320px] max-w-full items-center justify-center rounded-[12px] border border-dashed border-muted-foreground/20">
            <Text class="text-[13px] text-muted-foreground">Right-click here</Text>
          </View>
        </ContextMenuTrigger>
        <ContextMenuContent width={224}>
          <MenuItem value="cut" label="Cut" shortcut="mod+x" />
          <MenuItem value="copy" label="Copy" shortcut="mod+c" />
          <MenuItem value="paste" label="Paste" shortcut="mod+v" />
          <DropdownSeparator />
          <MenuItem value="delete" label="Delete" destructive />
        </ContextMenuContent>
      </ContextMenu>
    </View>
  );
}
