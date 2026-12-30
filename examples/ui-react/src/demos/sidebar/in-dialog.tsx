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
} from "@zerx-ui/react";
import { reactProps } from "@zerx-ui/react/adapter";
import { Icon } from "@zerx-ui/react/icon";
import { useState, type CSSProperties } from "react";
import { glyphs } from "./_shared.tsx";

const sections = {
  Profile: { icon: glyphs.users, rows: [["Display name", "Ada Lovelace"], ["Email", "ada@northwind.dev"]] },
  Schedule: { icon: glyphs.calendar, rows: [["Time zone", "Europe/London"], ["Week starts", "Monday"]] },
  Billing: { icon: glyphs.card, rows: [["Plan", "Team, 12 seats"], ["Next invoice", "1 February"]] },
} as const;

type Section = keyof typeof sections;

const names = Object.keys(sections) as Section[];

const part = (name: Parameters<typeof dialogSettingsAttrs>[0]) => reactProps(dialogSettingsAttrs(name));

export default function InDialog() {
  const [section, setSection] = useState<Section>("Profile");

  return (
    <Dialog>
      <DialogTrigger asChild>
        <Button variant="secondary">Open settings</Button>
      </DialogTrigger>
      <DialogContent size="xl" className={DIALOG_SETTINGS}>
        <div {...part("aside")}>
          <div {...part("aside-header")}>
            <DialogTitle>Settings</DialogTitle>
            <DialogDescription className={DIALOG_SR_ONLY}>Account settings for this workspace.</DialogDescription>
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
                        <SidebarMenuButton
                          icon={<Icon glyph={sections[name].icon} />}
                          isActive={name === section}
                          onClick={() => setSection(name)}
                        >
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
              <Select value={section} onValueChange={(value) => setSection(value as Section)}>
                <SelectTrigger aria-label="Section" />
                <SelectContent>
                  {names.map((name) => (
                    <SelectItem key={name} value={name} label={name} />
                  ))}
                </SelectContent>
              </Select>
            </div>
            <h3 {...part("heading")}>{section}</h3>
          </div>
          <div {...reactProps(dialogScrollAttrs())}>
            <div key={section}>
              {sections[section].rows.map(([label, value]) => (
                <div key={label} {...part("row")}>
                  <div {...part("row-text")}>
                    <div {...part("label")}>{label}</div>
                    <div {...part("description")}>{value}</div>
                  </div>
                  <Button variant="secondary">
                    Change
                  </Button>
                </div>
              ))}
            </div>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}
