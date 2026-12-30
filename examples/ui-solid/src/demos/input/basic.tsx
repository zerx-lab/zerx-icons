import { Input } from "@zerx-ui/solid";

export default function Basic() {
  return (
    <div style={{ width: "320px", "max-width": "100%" }}>
      <Input type="email" placeholder="you@company.com" ariaLabel="Email" />
    </div>
  );
}
