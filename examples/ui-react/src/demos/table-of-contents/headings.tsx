import { TableOfContents, useHeadings } from "@zerx-ui/react";
import { useRef } from "react";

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
  const article = useRef<HTMLElement>(null);
  const items = useHeadings(article);

  return (
    <div style={{ position: "relative", width: "100%", height: 380 }}>
      <article ref={article} tabIndex={-1} style={{ height: "100%", overflowY: "auto", padding: "0 72px 0 24px" }}>
        {headings.map(([Tag, id, title]) => (
          <section key={id}>
            <Tag id={id} style={{ margin: 0, padding: "24px 0 8px", fontSize: Tag === "h2" ? 16 : 14 }}>
              {title}
            </Tag>
            <p style={{ margin: 0, color: "var(--zx-muted-foreground)" }}>
              Add the package, import the stylesheet once and render a component. Nothing else needs configuring, and
              every value you might want to change is a CSS variable.
            </p>
            <p style={{ color: "var(--zx-muted-foreground)" }}>
              The defaults are chosen to look right on their own, so start there and adjust only what your product
              actually needs.
            </p>
          </section>
        ))}
      </article>
      <div style={{ position: "absolute", top: 0, bottom: 0, right: 24, display: "flex", alignItems: "center" }}>
        <TableOfContents items={items} side="right" />
      </div>
    </div>
  );
}
