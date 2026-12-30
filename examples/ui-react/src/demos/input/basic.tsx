import { Input } from "@zerx-ui/react";

export default function Basic() {
  return (
    <div style={{ width: 320, maxWidth: "100%" }}>
      <Input type="email" placeholder="you@company.com" ariaLabel="Email" />
    </div>
  );
}
