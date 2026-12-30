import { Button, Input } from "@zerx-ui/solid";

export default function WithButton() {
  return (
    <div style={{ display: "flex", gap: "8px", width: "384px", "max-width": "100%" }}>
      <Input type="email" placeholder="you@company.com" ariaLabel="Email" />
      <Button>Subscribe</Button>
    </div>
  );
}
