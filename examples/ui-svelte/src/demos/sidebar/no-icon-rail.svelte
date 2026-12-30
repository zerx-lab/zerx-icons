<script lang="ts">
  import {
    Button,
    Sidebar,
    SidebarContent,
    SidebarGroup,
    SidebarInset,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    Tooltip,
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import Frame from "./_Frame.svelte";
  import { glyphs } from "./_shared.ts";

  const items = [
    { name: "Home", icon: glyphs.home },
    { name: "Inbox", icon: glyphs.inbox },
    { name: "Analytics", icon: glyphs.chart },
    { name: "Documents", icon: glyphs.book },
    { name: "Billing", icon: glyphs.card },
  ];

  /** 前五步在图标栏上逐个找,后四步直接浮出完整侧栏。 */
  const STEPS = 9;
  const STEP = 900;

  const caption = "margin: 0 0 8px; color: var(--zx-muted-foreground)";
  const box = "height: 300px; overflow: hidden; border-radius: var(--zx-radius-container); box-shadow: var(--zx-shadow-2)";

  let step = $state(0);
  $effect(() => {
    const timer = setInterval(() => (step = (step + 1) % STEPS), STEP);
    return () => clearInterval(timer);
  });
  const hunting = $derived(step < items.length);
</script>

<div style="display: grid; grid-template-columns: 1fr 1fr; gap: 24px; width: 100%; height: 380px; padding: 16px">
  <div>
    <p style={caption}>Icon rail: hover each icon until you find Billing.</p>
    <div style={box}>
      <nav style="display: flex; flex-direction: column; align-items: center; gap: 4px; width: 52px; height: 100%; padding: 8px">
        {#each items as item, index (item.name)}
          <Tooltip content={item.name} side="right" open={step === index}>
            {#snippet child(props)}
              <Button {...props} variant="ghost" size="icon" label={item.name} active={step === index}>
                <Icon glyph={item.icon} />
              </Button>
            {/snippet}
          </Tooltip>
        {/each}
      </nav>
    </div>
  </div>
  <div>
    <p style={caption}>Peek: every name is there at once.</p>
    <div style={box}>
      <Frame height={300} open={!hunting} shortcut={null} width="11rem">
        <Sidebar variant="floating" rail={false}>
          <SidebarContent>
            <SidebarGroup>
              <SidebarMenu>
                {#each items as item (item.name)}
                  <SidebarMenuItem>
                    <SidebarMenuButton isActive={!hunting && item.name === "Billing"}>
                      {#snippet icon()}
                        <Icon glyph={item.icon} />
                      {/snippet}
                      {item.name}
                    </SidebarMenuButton>
                  </SidebarMenuItem>
                {/each}
              </SidebarMenu>
            </SidebarGroup>
          </SidebarContent>
        </Sidebar>
        <SidebarInset />
      </Frame>
    </div>
  </div>
</div>
