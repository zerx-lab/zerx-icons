import { Button } from "@zerx-ui/solid";
import { For } from "solid-js";

const variants = [
  ["primary", "Primary"],
  ["secondary", "Secondary"],
  ["tertiary", "Tertiary"],
  ["ghost", "Ghost"],
  ["destructive", "Delete"],
] as const;

function Buttons() {
  return <For each={variants}>{([variant, label]) => <Button variant={variant}>{label}</Button>}</For>;
}

export default function Variants() {
  return (
    <div style={{ display: "inline-flex", "flex-direction": "column", gap: "32px" }}>
      <div style={{ display: "flex", gap: "8px" }}>
        <Buttons />
      </div>
      <div style={{ display: "flex", "flex-direction": "column", gap: "8px" }}>
        <Buttons />
      </div>
    </div>
  );
}
