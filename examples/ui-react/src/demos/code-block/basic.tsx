import { CodeBlock } from "@zerx-ui/react";

const code = `export function Greeting({ name }: { name: string }) {
  return <p className="greeting">Hello, {name}!</p>;
}`;

export default function Basic() {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 12, width: "100%", maxWidth: 480 }}>
      <CodeBlock code={code} language="tsx" />
      <CodeBlock code={code} language="tsx" title="greeting.tsx" lineNumbers />
    </div>
  );
}
