// 侧栏示例共用的预览框尺寸、图标与组合部件。
import { effect, signal, Text, View } from "nsh";
import type { JSX } from "nsh/jsx-runtime";
import {
  DropdownContent,
  DropdownMenu,
  DropdownSeparator,
  DropdownTrigger,
  Icon,
  MenuItem,
  SidebarAvatar,
  SidebarCallout,
  SidebarCalloutBanner,
  SidebarCallouts,
  SidebarGroupAction,
  SidebarInput,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  SidebarRowChevron,
  SidebarTopbar,
  SidebarTrigger,
  SidebarWorkspace,
  Typography,
  type Glyph,
  type SidebarPeek,
} from "zerx-ui-nsh";

export const glyphs = {
  home: "M4 11l8-7 8 7M6 10v10h12V10",
  inbox: "M4 13l3-8h10l3 8v6H4zM4 13h5l1.5 2.5h3L15 13h5",
  calendar: "M5 6h14v14H5zM5 10h14M9 4v4M15 4v4",
  chart: "M6 20v-8M12 20V5M18 20v-6",
  folder: "M4 6h5l2 2h9v11H4z",
  book: "M5 5h5a2 2 0 0 1 2 2v12a2 2 0 0 0-2-2H5zM19 5h-5a2 2 0 0 0-2 2v12a2 2 0 0 1 2-2h5z",
  users:
    "M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM3 20c0-3.5 2.5-5.5 6-5.5s6 2 6 5.5M16 5a3 3 0 0 1 0 6M18 15c2 .8 3 2.5 3 5",
  card: "M4 6h16v12H4zM4 10h16",
  star: "M12 4l2.4 5 5.6.8-4 3.9 1 5.5-5-2.7-5 2.7 1-5.5-4-3.9 5.6-.8z",
};

/** 预览框的尺寸:高度固定。Provider 默认至少占满窗口高,这里放开。 */
export const frame = (height = 560) => ({ height, minHeight: 0, overflow: "hidden" as const });

/** 560 高的预览框。放不下时贴上边(同网页的 `place-items: safe center`)。 */
export function Frame(props: { peek?: SidebarPeek; defaultOpen?: boolean; children: JSX.Element }) {
  return (
    <View class="flex-auto min-h-0 self-stretch items-center">
      <SidebarProvider
        mobileBreakpoint={0}
        peek={props.peek ?? "none"}
        defaultOpen={props.defaultOpen ?? true}
        style={frame()}
      >
        {props.children}
      </SidebarProvider>
    </View>
  );
}

/** 主区:顶栏里的开关按钮加几块占位内容。 */
export function Page(props: { title: string; note?: string }) {
  return (
    <SidebarInset>
      <SidebarTopbar>
        <SidebarTrigger />
        <Text>{props.title}</Text>
      </SidebarTopbar>
      <View class="gap-3 px-4 pt-2 pb-4">
        {props.note ? <Text class="text-muted-foreground">{props.note}</Text> : null}
        {[88, 160, 120].map((height) => (
          <View class="shrink-0 rounded-[12px] bg-black/[0.04] dark:bg-white/[0.06]" style={{ height }} />
        ))}
      </View>
    </SidebarInset>
  );
}

/** 下拉菜单宽度:取 240 与「触发行宽 + 10」中较大者。 */
function menuWidth() {
  const trigger = signal(0);
  return {
    measure: ({ bounds }: { bounds: { size: { width: number } } }) => trigger.set(bounds.size.width),
    width: () => Math.max(240, trigger() + 10),
  };
}

const workspaces = ["Northwind", "Fabrikam", "Contoso"];

export function Workspace() {
  const name = signal("Northwind");
  const menu = menuWidth();
  return (
    <SidebarWorkspace mark={name().charAt(0)}>
      <View onLayout={menu.measure}>
        <SidebarMenu>
          <SidebarMenuItem>
            <DropdownMenu>
              <DropdownTrigger>
                <SidebarMenuButton>
                  {name()}
                  <Icon name="chevronDown" />
                </SidebarMenuButton>
              </DropdownTrigger>
              <DropdownContent width={menu.width()}>
                {workspaces.map((item) => (
                  <MenuItem value={item} label={item} checked={item === name()} onSelect={() => name.set(item)} />
                ))}
                <DropdownSeparator />
                <MenuItem value="new" label="New workspace" />
              </DropdownContent>
            </DropdownMenu>
          </SidebarMenuItem>
        </SidebarMenu>
      </View>
    </SidebarWorkspace>
  );
}

export function UserRow() {
  const menu = menuWidth();
  return (
    <View onLayout={menu.measure}>
      <SidebarMenu>
        <SidebarMenuItem>
          <DropdownMenu>
            <DropdownTrigger>
              <SidebarMenuButton icon={<SidebarAvatar>AL</SidebarAvatar>}>
                Ada Lovelace
                <SidebarRowChevron>
                  <Icon name="chevronsUpDown" />
                </SidebarRowChevron>
              </SidebarMenuButton>
            </DropdownTrigger>
            <DropdownContent side="top" sideOffset={6} width={menu.width()}>
              <MenuItem value="account" label="Account" />
              <MenuItem value="billing" label="Billing" />
              <MenuItem value="notifications" label="Notifications" />
              <DropdownSeparator />
              <MenuItem value="signout" label="Sign out" />
            </DropdownContent>
          </DropdownMenu>
        </SidebarMenuItem>
      </SidebarMenu>
    </View>
  );
}

export function Search() {
  return <SidebarInput placeholder="Search" label="Search" icon={<Icon name="search" />} shortcut="mod+k" />;
}

/** 分区标题或头尾行里的图标按钮。 */
export function IconAction(props: { label: string; name?: Glyph; d?: string }) {
  return (
    <SidebarGroupAction label={props.label}>
      <Icon name={props.name} d={props.d} />
    </SidebarGroupAction>
  );
}

const callouts = [
  { id: "trial", title: "Trial ends Friday", body: "Add a card to keep your history." },
  { id: "invite", title: "Invite your team", body: "Three seats are still free." },
  { id: "update", title: "Version 4 is out", body: "Faster search and saved views." },
];

/** 提示卡堆叠;全部关掉后过一会儿补回来。 */
export function Callouts(props: { banner?: boolean }) {
  const items = signal(callouts);
  effect(() => {
    if (items().length > 0) return;
    const timer = setTimeout(() => items.set(callouts), 1600);
    return () => clearTimeout(timer);
  });
  return (
    <SidebarCallouts
      expandable={!props.banner}
      onDismiss={({ value }) => items.update((list) => list.filter((item) => item.id !== value))}
    >
      <Each of={items()} key={(item) => item.id}>
        {(item) => (
          <SidebarCallout value={item().id} label={`Dismiss ${item().title}`}>
            {props.banner ? <SidebarCalloutBanner /> : null}
            <View class="py-2 pl-3 pr-9">
              <Text class="font-semibold">{item().title}</Text>
              <Typography variant="caption" muted text={item().body} />
            </View>
          </SidebarCallout>
        )}
      </Each>
    </SidebarCallouts>
  );
}
