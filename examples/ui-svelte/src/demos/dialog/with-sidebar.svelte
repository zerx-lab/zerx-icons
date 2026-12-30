<script lang="ts">
  import {
    Button,
    Dialog,
    DIALOG_SETTINGS,
    DIALOG_SR_ONLY,
    DialogContent,
    DialogDescription,
    dialogScrollAttrs,
    dialogSettingsAttrs,
    DialogTitle,
    DialogTrigger,
    Sidebar,
    SidebarContent,
    SidebarGroup,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarProvider,
  } from "@zerx-ui/svelte";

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

  let section = $state<Section>("General");
  const current = $derived(sections[section]);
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
        <DialogDescription class={DIALOG_SR_ONLY}>Preferences for this workspace.</DialogDescription>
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
          <select aria-label="Section" bind:value={section}>
            {#each names as name (name)}
              <option>{name}</option>
            {/each}
          </select>
        </div>
        <h3 {...dialogSettingsAttrs("heading")}>{section}</h3>
        <p {...dialogSettingsAttrs("subheading")}>{current.summary}</p>
      </div>
      <div {...dialogScrollAttrs()}>
        {#key section}
          <div>
            {#each current.rows as [label, description] (label)}
              <div {...dialogSettingsAttrs("row")}>
                <div {...dialogSettingsAttrs("row-text")}>
                  <div {...dialogSettingsAttrs("label")}>{label}</div>
                  <div {...dialogSettingsAttrs("description")}>{description}</div>
                </div>
                <input type="checkbox" aria-label={label} checked />
              </div>
            {/each}
          </div>
        {/key}
      </div>
    </div>
  </DialogContent>
</Dialog>
