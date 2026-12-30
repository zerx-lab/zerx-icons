/** 侧栏示例共用的预览框、图标与组合部件。 */
import { chevronDown, chevronsUpDown, close, plus, search, type Glyph } from "@zerx-ui/core/glyphs";
import { SIDEBAR_POPUP, sidebarCalloutsBehavior, sidebarPart } from "@zerx-ui/core/sidebar";
import {
  DropdownContent,
  DropdownMenu,
  DropdownSeparator,
  DropdownTrigger,
  KbdGroup,
  MenuItem,
  SidebarGroupAction,
  SidebarInput,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  SidebarTrigger,
  type SidebarProviderProps,
} from "@zerx-ui/solid";
import { createBehavior, domAttrs } from "@zerx-ui/solid/adapter";
import { createEffect, createSignal, For, onCleanup, Show, splitProps, type JSX } from "solid-js";

const glyph = (...paths: string[]): Glyph => ({ viewBox: "0 0 24 24", paths });

export const glyphs = {
  home: glyph("M4 11l8-7 8 7", "M6 10v10h12V10"),
  inbox: glyph("M4 13l3-8h10l3 8v6H4z", "M4 13h5l1.5 2.5h3L15 13h5"),
  calendar: glyph("M5 6h14v14H5z", "M5 10h14", "M9 4v4", "M15 4v4"),
  chart: glyph("M6 20v-8", "M12 20V5", "M18 20v-6"),
  folder: glyph("M4 6h5l2 2h9v11H4z"),
  book: glyph("M5 5h5a2 2 0 0 1 2 2v12a2 2 0 0 0-2-2H5z", "M19 5h-5a2 2 0 0 0-2 2v12a2 2 0 0 1 2-2h5z"),
  users: glyph("M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7z", "M3 20c0-3.5 2.5-5.5 6-5.5s6 2 6 5.5", "M16 5a3 3 0 0 1 0 6", "M18 15c2 .8 3 2.5 3 5"),
  card: glyph("M4 6h16v12H4z", "M4 10h16"),
  star: glyph("M12 4l2.4 5 5.6.8-4 3.9 1 5.5-5-2.7-5 2.7 1-5.5-4-3.9 5.6-.8z"),
};

export function Icon(props: { glyph: Glyph }) {
  return (
    <svg
      viewBox={props.glyph.viewBox}
      fill="none"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <For each={props.glyph.paths}>{(d) => <path d={d} />}</For>
    </svg>
  );
}

/** 预览框:高度固定,永远按桌面布局,不写 cookie,也就不会贴到页面上。 */
export function Frame(props: Omit<SidebarProviderProps, "style"> & { height?: number; style?: JSX.CSSProperties }) {
  const [local, rest] = splitProps(props, ["height", "style"]);
  const height = () => `${local.height ?? 560}px`;
  return (
    <SidebarProvider
      mobileBreakpoint={0}
      persist={false}
      style={{ "--sidebar-height": height(), height: height(), overflow: "hidden", ...local.style }}
      {...rest}
    />
  );
}

/** 主区:顶栏里的开关按钮加几块占位内容。 */
export function Page(props: { title: string; note?: string }) {
  return (
    <SidebarInset>
      <div {...domAttrs(sidebarPart("topbar"))}>
        <SidebarTrigger />
        <span>{props.title}</span>
      </div>
      <div style={{ display: "grid", gap: "12px", padding: "8px 16px 16px" }}>
        <Show when={props.note}>
          <p style={{ margin: 0, color: "var(--zx-muted-foreground)" }}>{props.note}</p>
        </Show>
        <For each={[88, 160, 120]}>
          {(height) => (
            <div style={{ height: `${height}px`, "border-radius": "var(--zx-radius-container)", background: "var(--zx-hover)" }} />
          )}
        </For>
      </div>
    </SidebarInset>
  );
}

const workspaces = ["Northwind", "Fabrikam", "Contoso"];

export function Workspace() {
  const [name, setName] = createSignal("Northwind");
  return (
    <div data-part="workspace">
      <SidebarMenu>
        <SidebarMenuItem>
          <DropdownMenu>
            <DropdownTrigger>
              <SidebarMenuButton>
                {name()}
                <span data-part="workspace-chevron" aria-hidden="true">
                  <Icon glyph={chevronDown} />
                </span>
              </SidebarMenuButton>
            </DropdownTrigger>
            <DropdownContent class={SIDEBAR_POPUP}>
              <For each={workspaces}>
                {(item) => <MenuItem value={item} label={item} checked={item === name()} onSelect={() => setName(item)} />}
              </For>
              <DropdownSeparator />
              <MenuItem value="new" label="New workspace" />
            </DropdownContent>
          </DropdownMenu>
        </SidebarMenuItem>
      </SidebarMenu>
      <span data-part="workspace-mark" aria-hidden="true">
        {name().charAt(0)}
      </span>
      <span data-part="workspace-trigger">
        <SidebarTrigger size="icon-compact" />
      </span>
    </div>
  );
}

export function UserRow() {
  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <DropdownMenu>
          <DropdownTrigger>
            <SidebarMenuButton
              icon={
                <span data-part="avatar" style={{ display: "grid", "place-items": "center", "font-size": "9px" }}>
                  AL
                </span>
              }
            >
              Ada Lovelace
              <span data-part="row-chevron" aria-hidden="true">
                <Icon glyph={chevronsUpDown} />
              </span>
            </SidebarMenuButton>
          </DropdownTrigger>
          <DropdownContent class={SIDEBAR_POPUP} side="top" sideOffset={6}>
            <MenuItem value="account" label="Account" />
            <MenuItem value="billing" label="Billing" />
            <MenuItem value="notifications" label="Notifications" />
            <DropdownSeparator />
            <MenuItem value="signout" label="Sign out" />
          </DropdownContent>
        </DropdownMenu>
      </SidebarMenuItem>
    </SidebarMenu>
  );
}

export function Search() {
  return (
    <div data-part="search">
      <Icon glyph={search} />
      <SidebarInput placeholder="Search" aria-label="Search" />
      <KbdGroup keys="mod+k" data-part="search-keys" />
    </div>
  );
}

export function IconAction(props: { label: string; glyph: Glyph }) {
  return (
    <SidebarGroupAction label={props.label}>
      <Icon glyph={props.glyph} />
    </SidebarGroupAction>
  );
}

export const NewAction = () => <IconAction label="New page" glyph={plus} />;

export interface Callout {
  id: string;
  title: string;
  body: string;
}

const callouts: Callout[] = [
  { id: "trial", title: "Trial ends Friday", body: "Add a card to keep your history." },
  { id: "invite", title: "Invite your team", body: "Three seats are still free." },
  { id: "update", title: "Version 4 is out", body: "Faster search and saved views." },
];

/** 提示卡堆叠;全部关掉后过一会儿补回来。 */
export function Callouts(props: { banner?: boolean }) {
  const [items, setItems] = createSignal(callouts);
  createEffect(() => {
    if (items().length > 0) return;
    const timer = setTimeout(() => setItems(callouts), 1600);
    onCleanup(() => clearTimeout(timer));
  });
  const behavior = createBehavior(sidebarCalloutsBehavior, () => ({
    expandable: !props.banner,
    onDismiss: (id: string) => setItems((list) => list.filter((item) => item.id !== id)),
  }));
  return (
    <div {...domAttrs(sidebarPart("callouts"))} ref={behavior.ref}>
      <For each={items()}>
        {(item) => (
          <div data-part="callout" data-value={item.id}>
            <Show when={props.banner}>
              <div
                aria-hidden="true"
                style={{
                  height: "72px",
                  background: "linear-gradient(135deg, var(--zx-accent), color-mix(in oklab, var(--zx-accent) 20%, transparent))",
                }}
              />
            </Show>
            <div style={{ padding: "8px 36px 8px 12px" }}>
              <div style={{ "font-variation-settings": '"opsz" var(--zx-opsz-semibold)', "font-weight": "var(--zx-fw-semibold)" }}>
                {item.title}
              </div>
              <div style={{ color: "var(--zx-muted-foreground)", "font-size": "var(--zx-fs-caption)", "line-height": "var(--zx-lh-caption)" }}>
                {item.body}
              </div>
            </div>
            <span data-part="callout-close" style={{ position: "absolute", top: "6px", right: "6px" }}>
              <IconAction label={`Dismiss ${item.title}`} glyph={close} />
            </span>
          </div>
        )}
      </For>
    </div>
  );
}
