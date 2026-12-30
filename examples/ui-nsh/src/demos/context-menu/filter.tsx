import { signal, Text, View } from "nsh";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuTrigger,
  DropdownSeparator,
  MenuItem,
} from "zerx-ui-nsh";

const files = ["brief.md", "budget.xlsx", "launch-plan.pdf", "logo.svg"];

export default function Filter() {
  const file = signal("");
  const open = signal(false);

  return (
    <View class="h-[348px] flex-row items-start justify-center">
      <ContextMenu onOpenChange={({ value }) => open.set(value)}>
        <View class="w-[280px] max-w-full rounded-[12px] border border-muted-foreground/20 p-1">
          <Text class="px-2 py-1.5 text-[13px] leading-5 text-muted-foreground">Only file rows open the menu</Text>
          {files.map((name) => (
            // 原生目标没有按元素过滤:每一行各自是一个触发区,共用一份内容。
            <ContextMenuTrigger onOpen={() => file.set(name)}>
              <View focusable class={`rounded-[8px] p-2 ${open() && file() === name ? "bg-muted-foreground/10" : ""}`}>
                <Text class="text-[13px] leading-5">{name}</Text>
              </View>
            </ContextMenuTrigger>
          ))}
        </View>
        <ContextMenuContent width={192}>
          <MenuItem value="open" label="Open" />
          <MenuItem value="rename" label="Rename" />
          <MenuItem value="duplicate" label="Duplicate" shortcut="mod+d" />
          <DropdownSeparator />
          <MenuItem value="delete" label="Delete" destructive />
        </ContextMenuContent>
      </ContextMenu>
    </View>
  );
}
