import { TableOfContents } from "@zerx-ui/solid";
import { For } from "solid-js";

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
] as const;

export default function Playground(props: Props) {
  const side = () => props.side ?? "left";
  const level = (section: (typeof sections)[number]) => Math.min(section.level, Number(props.levels ?? "3")) as 1 | 2 | 3;

  return (
    <div style={{ position: "relative", width: "100%", height: "380px" }}>
      <article
        tabindex={-1}
        style={{ height: "100%", "overflow-y": "auto", padding: side() === "left" ? "0 24px 0 72px" : "0 72px 0 24px" }}
      >
        <For each={sections}>
          {(section) => (
            <section>
              <h2
                id={section.id}
                style={{ margin: 0, padding: "24px 0 8px", "font-size": level(section) === 1 ? "16px" : "14px" }}
              >
                {section.label}
              </h2>
              <p style={{ margin: 0, color: "var(--zx-muted-foreground)" }}>
                Everything in this section applies to every workspace. Settings made on a project take priority over
                the workspace defaults, and members see the change the next time the page loads.
              </p>
            </section>
          )}
        </For>
      </article>
      <div style={{ position: "absolute", top: 0, bottom: 0, [side()]: "24px", display: "flex", "align-items": "center" }}>
        <TableOfContents items={sections.map((section) => ({ ...section, level: level(section) }))} side={side()} />
      </div>
    </div>
  );
}
