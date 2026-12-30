import { colorScheme, effect, signal, View } from "nsh";
import {
  Button,
  Icon,
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  Tooltip,
  Typography,
} from "zerx-ui-nsh";

import { frame, glyphs } from "./_shared";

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

// 同 shadow-2
const shadows = {
  light: "0 0 0 1px rgba(0, 0, 0, 0.06), 0 1px 1px -0.5px rgba(0, 0, 0, 0.06)",
  dark: "inset 0 1px 0 0 rgba(255, 255, 255, 0.01), inset 0 0 0 1px rgba(255, 255, 255, 0.02), 0 1px 1px -0.5px rgba(0, 0, 0, 0.18)",
};

export default function NoIconRail() {
  const step = signal(0);
  effect(() => {
    const timer = setInterval(() => step.update((value) => (value + 1) % STEPS), STEP);
    return () => clearInterval(timer);
  });
  const hunting = () => step() < items.length;
  const box = () => ({ height: 300, overflow: "hidden" as const, boxShadow: shadows[colorScheme()] });

  return (
    <View class="flex-row gap-6 w-full p-4" style={{ height: 380 }}>
      <View class="flex-1 min-w-0">
        <View class="mb-2">
          <Typography muted text="Icon rail: hover each icon until you find Billing." />
        </View>
        <View class="rounded-[12px]" style={box()}>
          <View class="items-center gap-1 p-2 h-full" style={{ width: 52 }}>
            {items.map((item, index) => (
              <Tooltip content={item.name} side="right" open={step() === index}>
                <Button variant="ghost" size="icon" label={item.name} active={step() === index}>
                  <Icon d={item.icon} />
                </Button>
              </Tooltip>
            ))}
          </View>
        </View>
      </View>
      <View class="flex-1 min-w-0">
        <View class="mb-2">
          <Typography muted text="Peek: every name is there at once." />
        </View>
        <View class="rounded-[12px]" style={box()}>
          <SidebarProvider mobileBreakpoint={0} open={!hunting()} shortcut={null} width={176} style={frame(300)}>
            <Sidebar variant="floating" rail={false}>
              <SidebarContent>
                <SidebarGroup>
                  <SidebarMenu>
                    {items.map((item) => (
                      <SidebarMenuItem>
                        <SidebarMenuButton icon={<Icon d={item.icon} />} isActive={!hunting() && item.name === "Billing"}>
                          {item.name}
                        </SidebarMenuButton>
                      </SidebarMenuItem>
                    ))}
                  </SidebarMenu>
                </SidebarGroup>
              </SidebarContent>
            </Sidebar>
            <SidebarInset />
          </SidebarProvider>
        </View>
      </View>
    </View>
  );
}
