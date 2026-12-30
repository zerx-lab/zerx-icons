import { Button, Sidebar, SidebarContent, SidebarGroup, SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuItem, Tooltip } from "@zerx-ui/react";
import { Icon } from "@zerx-ui/react/icon";
import { useEffect, useState, type CSSProperties } from "react";
import { Frame, glyphs } from "./_shared.tsx";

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

const caption: CSSProperties = { margin: "0 0 8px", color: "var(--zx-muted-foreground)" };
const box: CSSProperties = {
  height: 300,
  overflow: "hidden",
  borderRadius: "var(--zx-radius-container)",
  boxShadow: "var(--zx-shadow-2)",
};

export default function NoIconRail() {
  const [step, setStep] = useState(0);
  useEffect(() => {
    const timer = setInterval(() => setStep((value) => (value + 1) % STEPS), STEP);
    return () => clearInterval(timer);
  }, []);
  const hunting = step < items.length;

  return (
    <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 24, width: "100%", height: 380, padding: 16 }}>
      <div>
        <p style={caption}>Icon rail: hover each icon until you find Billing.</p>
        <div style={box}>
          <nav style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: 4, width: 52, height: "100%", padding: 8 }}>
            {items.map((item, index) => (
              <Tooltip key={item.name} content={item.name} side="right" open={step === index}>
                <Button variant="ghost" size="icon" label={item.name} active={step === index}>
                  <Icon glyph={item.icon} />
                </Button>
              </Tooltip>
            ))}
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
                    {items.map((item) => (
                      <SidebarMenuItem key={item.name}>
                        <SidebarMenuButton icon={<Icon glyph={item.icon} />} isActive={!hunting && item.name === "Billing"}>
                          {item.name}
                        </SidebarMenuButton>
                      </SidebarMenuItem>
                    ))}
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
