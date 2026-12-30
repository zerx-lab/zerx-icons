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
} from "@zerx-ui/solid";
import { createSignal, For, onCleanup, onMount, type JSX } from "solid-js";
import { Frame, glyphs, Icon } from "./_shared.tsx";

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

const caption: JSX.CSSProperties = { margin: "0 0 8px", color: "var(--zx-muted-foreground)" };
const box: JSX.CSSProperties = {
  height: "300px",
  overflow: "hidden",
  "border-radius": "var(--zx-radius-container)",
  "box-shadow": "var(--zx-shadow-2)",
};

export default function NoIconRail() {
  const [step, setStep] = createSignal(0);
  onMount(() => {
    const timer = setInterval(() => setStep((value) => (value + 1) % STEPS), STEP);
    onCleanup(() => clearInterval(timer));
  });
  const hunting = () => step() < items.length;

  return (
    <div
      style={{ display: "grid", "grid-template-columns": "1fr 1fr", gap: "24px", width: "100%", height: "380px", padding: "16px" }}
    >
      <div>
        <p style={caption}>Icon rail: hover each icon until you find Billing.</p>
        <div style={box}>
          <nav
            style={{
              display: "flex",
              "flex-direction": "column",
              "align-items": "center",
              gap: "4px",
              width: "52px",
              height: "100%",
              padding: "8px",
            }}
          >
            <For each={items}>
              {(item, index) => (
                <Tooltip content={item.name} side="right" open={step() === index()}>
                  <Button variant="ghost" size="icon" label={item.name} active={step() === index()}>
                    <Icon glyph={item.icon} />
                  </Button>
                </Tooltip>
              )}
            </For>
          </nav>
        </div>
      </div>
      <div>
        <p style={caption}>Peek: every name is there at once.</p>
        <div style={box}>
          <Frame height={300} open={!hunting()} shortcut={null} width="11rem">
            <Sidebar variant="floating" rail={false}>
              <SidebarContent>
                <SidebarGroup>
                  <SidebarMenu>
                    <For each={items}>
                      {(item) => (
                        <SidebarMenuItem>
                          <SidebarMenuButton icon={<Icon glyph={item.icon} />} isActive={!hunting() && item.name === "Billing"}>
                            {item.name}
                          </SidebarMenuButton>
                        </SidebarMenuItem>
                      )}
                    </For>
                  </SidebarMenu>
                </SidebarGroup>
              </SidebarContent>
            </Sidebar>
            <SidebarInset />
          </Frame>
        </div>
      </div>
    </div>
  );
}
