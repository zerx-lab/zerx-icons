import { Button } from "@zerx-ui/react";

const variants = [
  ["primary", "Primary"],
  ["secondary", "Secondary"],
  ["tertiary", "Tertiary"],
  ["ghost", "Ghost"],
  ["destructive", "Delete"],
] as const;

export default function Variants() {
  const buttons = variants.map(([variant, label]) => (
    <Button key={variant} variant={variant}>
      {label}
    </Button>
  ));
  return (
    <div style={{ display: "inline-flex", flexDirection: "column", gap: 32 }}>
      <div style={{ display: "flex", gap: 8 }}>{buttons}</div>
      <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>{buttons}</div>
    </div>
  );
}
