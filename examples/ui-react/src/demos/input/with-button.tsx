import { Button, Input } from "@zerx-ui/react";

export default function WithButton() {
  return (
    <div style={{ display: "flex", gap: 8, width: 384, maxWidth: "100%" }}>
      <Input type="email" placeholder="you@company.com" ariaLabel="Email" />
      <Button>Subscribe</Button>
    </div>
  );
}
