import { DIALOG_SETTINGS, DIALOG_SR_ONLY, dialogScrollAttrs, dialogSettingsAttrs } from "@zerx-ui/core/dialog";
import {
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
  DialogTrigger,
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

const sections = {
  General: {
    summary: "How the app starts and behaves.",
    rows: [
      ["Launch at login", "Open the app when you sign in."],
      ["Restore windows", "Reopen what you had open last time."],
      ["Spell checking", "Underline misspelled words as you type."],
    ],
  },
  Notifications: {
    summary: "What is worth interrupting you for.",
    rows: [
      ["Mentions", "Someone writes your name."],
      ["Replies", "Someone answers one of your threads."],
      ["Weekly digest", "A summary every Monday morning."],
    ],
  },
  Privacy: {
    summary: "What others can see about you.",
    rows: [
      ["Read receipts", "Show when you have read a message."],
      ["Online status", "Show when you are active."],
      ["Usage data", "Share anonymous statistics."],
    ],
  },
} as const;

type Section = keyof typeof sections;

const names = Object.keys(sections) as Section[];

const part = (name: Parameters<typeof dialogSettingsAttrs>[0]) => domAttrs(dialogSettingsAttrs(name));

export default function WithSidebar() {
  const [section, setSection] = createSignal<Section>("General");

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
            <DialogDescription class={DIALOG_SR_ONLY}>Preferences for this workspace.</DialogDescription>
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
                          <SidebarMenuButton isActive={name === section()} onClick={() => setSection(name)}>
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
              <select aria-label="Section" onChange={(event) => setSection(event.currentTarget.value as Section)}>
                <For each={names}>{(name) => <option selected={name === section()}>{name}</option>}</For>
              </select>
            </div>
            <h3 {...part("heading")}>{section()}</h3>
            <p {...part("subheading")}>{sections[section()].summary}</p>
          </div>
          <div {...domAttrs(dialogScrollAttrs())}>
            <Show when={section()} keyed>
              {(current) => (
                <div>
                  <For each={sections[current].rows}>
                    {([label, description]) => (
                      <div {...part("row")}>
                        <div {...part("row-text")}>
                          <div {...part("label")}>{label}</div>
                          <div {...part("description")}>{description}</div>
                        </div>
                        <input type="checkbox" aria-label={label} checked />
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
