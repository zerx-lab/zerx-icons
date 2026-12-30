import { TableOfContents } from "@zerx-ui/react";

const sections = [
  { id: "toc-basic-overview", label: "Overview", text: "A short tour of how releases move from a branch to your users." },
  { id: "toc-basic-branches", label: "Branches and reviews", text: "Every change starts on a branch and needs one approval." },
  { id: "toc-basic-checks", label: "Automated checks", text: "Types, tests and size budgets run before anything can merge." },
  { id: "toc-basic-previews", label: "Preview builds", text: "Each pull request gets its own address that lives for a week." },
  { id: "toc-basic-rollout", label: "Staged rollout", text: "Releases reach five percent of traffic first, then everyone." },
  { id: "toc-basic-rollback", label: "Rolling back", text: "One command restores the previous release in under a minute." },
];

export default function Basic() {
  return (
    <div style={{ position: "relative", width: "100%", height: 380 }}>
      <article tabIndex={-1} style={{ height: "100%", overflowY: "auto", padding: "0 24px 0 72px" }}>
        {sections.map((section) => (
          <section key={section.id}>
            <h2 id={section.id} style={{ margin: 0, padding: "24px 0 8px", fontSize: 16 }}>
              {section.label}
            </h2>
            <p style={{ margin: 0, color: "var(--zx-muted-foreground)" }}>{section.text}</p>
            <p style={{ color: "var(--zx-muted-foreground)" }}>
              Teams usually adjust this step to match how often they ship. Keep the defaults until a release actually
              hurts, then change one thing at a time and write down why.
            </p>
          </section>
        ))}
      </article>
      <div style={{ position: "absolute", top: 0, bottom: 0, left: 24, display: "flex", alignItems: "center" }}>
        <TableOfContents items={sections} />
      </div>
    </div>
  );
}
