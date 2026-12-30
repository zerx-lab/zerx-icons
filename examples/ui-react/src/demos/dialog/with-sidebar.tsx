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
} from "@zerx-ui/react";
import { reactProps } from "@zerx-ui/react/adapter";
import { useState, type CSSProperties } from "react";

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

const part = (name: Parameters<typeof dialogSettingsAttrs>[0]) => reactProps(dialogSettingsAttrs(name));

export default function WithSidebar() {
  const [section, setSection] = useState<Section>("General");
  const { summary, rows } = sections[section];

  return (
    <Dialog>
      <DialogTrigger asChild>
        <Button variant="secondary">Open settings</Button>
      </DialogTrigger>
      <DialogContent size="xl" className={DIALOG_SETTINGS}>
        <div {...part("aside")}>
          <div {...part("aside-header")}>
            <DialogTitle>Settings</DialogTitle>
            <DialogDescription className={DIALOG_SR_ONLY}>Preferences for this workspace.</DialogDescription>
          </div>
          <SidebarProvider
            persist={false}
            shortcut={null}
            mobileBreakpoint={0}
            width="13rem"
            style={{ flex: 1, minHeight: 0, "--sidebar-height": "100%" } as CSSProperties}
          >
            <Sidebar collapsible="none" bordered={false}>
              <SidebarContent>
                <SidebarGroup>
                  <SidebarMenu>
                    {names.map((name) => (
                      <SidebarMenuItem key={name}>
                        <SidebarMenuButton isActive={name === section} onClick={() => setSection(name)}>
                          {name}
                        </SidebarMenuButton>
                      </SidebarMenuItem>
                    ))}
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
              <select aria-label="Section" value={section} onChange={(event) => setSection(event.target.value as Section)}>
                {names.map((name) => (
                  <option key={name}>{name}</option>
                ))}
              </select>
            </div>
            <h3 {...part("heading")}>{section}</h3>
            <p {...part("subheading")}>{summary}</p>
          </div>
          <div {...reactProps(dialogScrollAttrs())}>
            <div key={section}>
              {rows.map(([label, description]) => (
                <div key={label} {...part("row")}>
                  <div {...part("row-text")}>
                    <div {...part("label")}>{label}</div>
                    <div {...part("description")}>{description}</div>
                  </div>
                  <input type="checkbox" aria-label={label} defaultChecked />
                </div>
              ))}
            </div>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}
