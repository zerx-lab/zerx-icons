import { Scroll, signal, Text, View } from "nsh";
import {
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogSettings,
  DialogSettingsPart,
  DialogTitle,
  DialogTrigger,
  Icon,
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
} from "zerx-ui-nsh";

import { glyphs } from "./_shared";

const sections = {
  Profile: { icon: glyphs.users, rows: [["Display name", "Ada Lovelace"], ["Email", "ada@northwind.dev"]] },
  Schedule: { icon: glyphs.calendar, rows: [["Time zone", "Europe/London"], ["Week starts", "Monday"]] },
  Billing: { icon: glyphs.card, rows: [["Plan", "Team, 12 seats"], ["Next invoice", "1 February"]] },
} as const;

type Section = keyof typeof sections;

const names = Object.keys(sections) as Section[];

export default function InDialog() {
  const section = signal<Section>("Profile");

  return (
    <Dialog>
      <DialogTrigger asChild>
        <Button variant="secondary">Open settings</Button>
      </DialogTrigger>
      <DialogContent size="xl" label="Settings">
        <DialogSettings>
          <DialogSettingsPart name="aside">
            <DialogSettingsPart name="aside-header">
              <DialogTitle>Settings</DialogTitle>
              <View class="absolute w-px h-px overflow-hidden">
                <DialogDescription>Account settings for this workspace.</DialogDescription>
              </View>
            </DialogSettingsPart>
            <SidebarProvider
              shortcut={null}
              mobileBreakpoint={0}
              width={208}
              style={{ flex: 1, minHeight: 0 }}
            >
              <Sidebar collapsible="none" bordered={false}>
                <SidebarContent>
                  <SidebarGroup>
                    <SidebarMenu>
                      {names.map((name) => (
                        <SidebarMenuItem>
                          <SidebarMenuButton
                            icon={<Icon d={sections[name].icon} />}
                            isActive={name === section()}
                            onClick={() => section.set(name)}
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
          </DialogSettingsPart>
          <DialogSettingsPart name="main">
            <DialogSettingsPart name="header">
              <DialogSettingsPart name="narrow">
                <Text>Settings</Text>
                <Select value={section()} onValueChange={({ value }) => section.set(value as Section)}>
                  <SelectTrigger ariaLabel="Section" />
                  <SelectContent>
                    {names.map((name) => (
                      <SelectItem value={name} label={name} />
                    ))}
                  </SelectContent>
                </Select>
              </DialogSettingsPart>
              <DialogSettingsPart name="heading">{section()}</DialogSettingsPart>
            </DialogSettingsPart>
            <Scroll class="flex-1">
              <DialogSettingsPart name="body">
                {sections[section()].rows.map(([label, value], index) => (
                  <DialogSettingsPart name="row" last={index === sections[section()].rows.length - 1}>
                    <DialogSettingsPart name="row-text">
                      <DialogSettingsPart name="label">{label}</DialogSettingsPart>
                      <DialogSettingsPart name="description">{value}</DialogSettingsPart>
                    </DialogSettingsPart>
                    <Button variant="secondary">Change</Button>
                  </DialogSettingsPart>
                ))}
              </DialogSettingsPart>
            </Scroll>
          </DialogSettingsPart>
        </DialogSettings>
      </DialogContent>
    </Dialog>
  );
}
