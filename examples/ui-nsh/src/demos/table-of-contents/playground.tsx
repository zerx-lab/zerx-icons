import { Text, View } from "nsh";
import { TableOfContents, TableOfContentsAnchor, TableOfContentsScroll } from "zerx-ui-nsh";

interface Props {
  side?: "left" | "right";
  levels?: "2" | "3";
}

const sections = [
  { id: "toc-playground-intro", label: "Introduction", level: 1 },
  { id: "toc-playground-concepts", label: "Core concepts", level: 1 },
  { id: "toc-playground-projects", label: "Projects", level: 2 },
  { id: "toc-playground-members", label: "Members and roles", level: 2 },
  { id: "toc-playground-guests", label: "Guest access", level: 3 },
  { id: "toc-playground-billing", label: "Billing", level: 1 },
  { id: "toc-playground-invoices", label: "Invoices", level: 2 },
  { id: "toc-playground-tax", label: "Tax numbers", level: 3 },
  { id: "toc-playground-support", label: "Support", level: 1 },
];

export default function Playground(props: Props) {
  const side = () => props.side ?? "left";

  return (
    <View class="relative w-full h-[380px]">
      <TableOfContentsScroll focusable={false}>
        <View class={side() === "left" ? "pl-[72px] pr-6" : "pr-[72px] pl-6"}>
          {sections.map((section) => (
            <View>
              <TableOfContentsAnchor id={section.id}>
                <Text class={`pt-6 pb-2 leading-5 font-bold text-foreground ${section.level === 1 ? "text-base" : "text-sm"}`}>
                  {section.label}
                </Text>
              </TableOfContentsAnchor>
              <Text class="text-[13px] leading-5 text-muted-foreground">
                Everything in this section applies to every workspace. Settings made on a project take priority over
                the workspace defaults, and members see the change the next time the page loads.
              </Text>
            </View>
          ))}
        </View>
      </TableOfContentsScroll>
      <View class={`absolute top-0 bottom-0 justify-center ${side() === "left" ? "left-6" : "right-6"}`}>
        <TableOfContents
          items={sections.map((section) => ({ ...section, level: Math.min(section.level, Number(props.levels ?? "3")) }))}
          side={side()}
        />
      </View>
    </View>
  );
}
