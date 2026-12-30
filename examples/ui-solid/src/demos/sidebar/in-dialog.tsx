import { DIALOG_SETTINGS, DIALOG_SR_ONLY, dialogScrollAttrs, dialogSettingsAttrs } from "@zerx-ui/core/dialog";
import {
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
  DialogTrigger,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
} from "@zerx-ui/solid";
import { domAttrs } from "@zerx-ui/solid/adapter";
import { createSignal, For, Show } from "solid-js";
import { glyphs, Icon } from "./_shared.tsx";

const sections = {
  Profile: { icon: glyphs.users, rows: [["Display name", "Ada Lovelace"], ["Email", "ada@northwind.dev"]] },
  Schedule: { icon: glyphs.calendar, rows: [["Time zone", "Europe/London"], ["Week starts", "Monday"]] },
  Billing: { icon: glyphs.card, rows: [["Plan", "Team, 12 seats"], ["Next invoice", "1 February"]] },
} as const;

type Section = keyof typeof sections;

const names = Object.keys(sections) as Section[];

const part = (name: Parameters<typeof dialogSettingsAttrs>[0]) => domAttrs(dialogSettingsAttrs(name));

export default function InDialog() {
  const [section, setSection] = createSignal<Section>("Profile");

  return (
    <Dialog>
      <DialogTrigger
        asChild={(props) => (
          <Button {...props} variant="secondary">
            Open settings
          </Button>
        )}
      />
      <DialogContent size="xl" class={DIALOG_SETTINGS}>
        <div {...part("aside")}>
          <div {...part("aside-header")}>
            <DialogTitle>Settings</DialogTitle>
            <DialogDescription class={DIALOG_SR_ONLY}>Account settings for this workspace.</DialogDescription>
          </div>
          <SidebarProvider
            persist={false}
            shortcut={null}
            mobileBreakpoint={0}
            width="13rem"
            style={{ flex: "1", "min-height": "0", "--sidebar-height": "100%" }}
          >
            <Sidebar collapsible="none" bordered={false}>
              <SidebarContent>
                <SidebarGroup>
                  <SidebarMenu>
                    <For each={names}>
                      {(name) => (
                        <SidebarMenuItem>
                          <SidebarMenuButton
                            icon={<Icon glyph={sections[name].icon} />}
                            isActive={name === section()}
                            onClick={() => setSection(name)}
                          >
                            {name}
                          </SidebarMenuButton>
                        </SidebarMenuItem>
                      )}
                    </For>
                  </SidebarMenu>
                </SidebarGroup>
              </SidebarContent>
            </Sidebar>
          </SidebarProvider>
        </div>
        <div {...part("main")}>
          <div {...part("header")}>
            <div {...part("narrow")}>
              <h2>Settings</h2>
              <Select value={section()} onValueChange={(value) => setSection(value as Section)}>
                <SelectTrigger aria-label="Section" />
                <SelectContent>
                  <For each={names}>{(name) => <SelectItem value={name} label={name} />}</For>
                </SelectContent>
              </Select>
            </div>
            <h3 {...part("heading")}>{section()}</h3>
          </div>
          <div {...domAttrs(dialogScrollAttrs())}>
            <Show when={section()} keyed>
              {(current) => (
                <div>
                  <For each={sections[current].rows}>
                    {([label, value]) => (
                      <div {...part("row")}>
                        <div {...part("row-text")}>
                          <div {...part("label")}>{label}</div>
                          <div {...part("description")}>{value}</div>
                        </div>
                        <Button variant="secondary">Change</Button>
                      </div>
                    )}
                  </For>
                </div>
              )}
            </Show>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}
