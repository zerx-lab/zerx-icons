<script lang="ts">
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
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import { glyphs } from "./_shared.ts";

  const sections = {
    Profile: { icon: glyphs.users, rows: [["Display name", "Ada Lovelace"], ["Email", "ada@northwind.dev"]] },
    Schedule: { icon: glyphs.calendar, rows: [["Time zone", "Europe/London"], ["Week starts", "Monday"]] },
    Billing: { icon: glyphs.card, rows: [["Plan", "Team, 12 seats"], ["Next invoice", "1 February"]] },
  } as const;

  type Section = keyof typeof sections;

  const names = Object.keys(sections) as Section[];

  let section = $state<Section>("Profile");
</script>

<Dialog>
  <DialogTrigger>
    {#snippet child(props)}
      <Button {...props} variant="secondary">Open settings</Button>
    {/snippet}
  </DialogTrigger>
  <DialogContent size="xl" class={DIALOG_SETTINGS}>
    <div {...dialogSettingsAttrs("aside")}>
      <div {...dialogSettingsAttrs("aside-header")}>
        <DialogTitle>Settings</DialogTitle>
        <DialogDescription class={DIALOG_SR_ONLY}>Account settings for this workspace.</DialogDescription>
      </div>
      <SidebarProvider
        persist={false}
        shortcut={null}
        mobileBreakpoint={0}
        width="13rem"
        style="flex: 1; min-height: 0; --sidebar-height: 100%"
      >
        <Sidebar collapsible="none" bordered={false}>
          <SidebarContent>
            <SidebarGroup>
              <SidebarMenu>
                {#each names as name (name)}
                  <SidebarMenuItem>
                    <SidebarMenuButton isActive={name === section} onclick={() => (section = name)}>
                      {#snippet icon()}
                        <Icon glyph={sections[name].icon} />
                      {/snippet}
                      {name}
                    </SidebarMenuButton>
                  </SidebarMenuItem>
                {/each}
              </SidebarMenu>
            </SidebarGroup>
          </SidebarContent>
        </Sidebar>
      </SidebarProvider>
    </div>
    <div {...dialogSettingsAttrs("main")}>
      <div {...dialogSettingsAttrs("header")}>
        <div {...dialogSettingsAttrs("narrow")}>
          <h2>Settings</h2>
          <Select value={section} onValueChange={(value) => (section = value as Section)}>
            <SelectTrigger aria-label="Section" />
            <SelectContent>
              {#each names as name (name)}
                <SelectItem value={name} label={name} />
              {/each}
            </SelectContent>
          </Select>
        </div>
        <h3 {...dialogSettingsAttrs("heading")}>{section}</h3>
      </div>
      <div {...dialogScrollAttrs()}>
        {#key section}
          <div>
            {#each sections[section].rows as [label, value] (label)}
              <div {...dialogSettingsAttrs("row")}>
                <div {...dialogSettingsAttrs("row-text")}>
                  <div {...dialogSettingsAttrs("label")}>{label}</div>
                  <div {...dialogSettingsAttrs("description")}>{value}</div>
                </div>
                <Button variant="secondary">Change</Button>
              </div>
            {/each}
          </div>
        {/key}
      </div>
    </div>
  </DialogContent>
</Dialog>
