import { Input } from "@zerx-ui/solid";

export default function Types() {
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "12px", width: "320px", "max-width": "100%" }}>
      <Input type="password" placeholder="Password" ariaLabel="Password" />
      <Input type="number" placeholder="Seats" ariaLabel="Seats" min={1} />
      <Input type="file" ariaLabel="Attachment" />
    </div>
  );
}
