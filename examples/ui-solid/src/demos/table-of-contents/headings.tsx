import { createHeadings, TableOfContents } from "@zerx-ui/solid";
import { For } from "solid-js";
import { Dynamic } from "solid-js/web";

const headings = [
  ["h2", "toc-headings-install", "Installation"],
  ["h3", "toc-headings-packages", "Package managers"],
  ["h3", "toc-headings-manual", "Manual setup"],
  ["h2", "toc-headings-theming", "Theming"],
  ["h3", "toc-headings-tokens", "Color tokens"],
  ["h3", "toc-headings-dark", "Following the system color scheme and overriding it per region"],
  ["h2", "toc-headings-upgrading", "Upgrading"],
] as const;

export default function Headings() {
  let article: HTMLElement | undefined;
  const items = createHeadings(() => article);

  return (
    <div style={{ position: "relative", width: "100%", height: "380px" }}>
      <article ref={article} tabindex={-1} style={{ height: "100%", "overflow-y": "auto", padding: "0 72px 0 24px" }}>
        <For each={headings}>
          {([tag, id, title]) => (
            <section>
              <Dynamic
                component={tag}
                id={id}
                style={{ margin: 0, padding: "24px 0 8px", "font-size": tag === "h2" ? "16px" : "14px" }}
              >
                {title}
              </Dynamic>
              <p style={{ margin: 0, color: "var(--zx-muted-foreground)" }}>
                Add the package, import the stylesheet once and render a component. Nothing else needs configuring, and
                every value you might want to change is a CSS variable.
              </p>
              <p style={{ color: "var(--zx-muted-foreground)" }}>
                The defaults are chosen to look right on their own, so start there and adjust only what your product
                actually needs.
              </p>
            </section>
          )}
        </For>
      </article>
      <div style={{ position: "absolute", top: 0, bottom: 0, right: "24px", display: "flex", "align-items": "center" }}>
        <TableOfContents items={items()} side="right" />
      </div>
    </div>
  );
}
