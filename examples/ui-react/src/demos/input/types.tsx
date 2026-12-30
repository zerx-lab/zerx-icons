import { Input } from "@zerx-ui/react";

export default function Types() {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 12, width: 320, maxWidth: "100%" }}>
      <Input type="password" placeholder="Password" ariaLabel="Password" />
      <Input type="number" placeholder="Seats" ariaLabel="Seats" min={1} />
      <Input type="file" ariaLabel="Attachment" />
    </div>
  );
}
