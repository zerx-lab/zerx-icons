import { Button } from "@zerx-ui/react";

function Icon({ d }: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d={d} />
    </svg>
  );
}

const plus = <Icon d="M12 5v14M5 12h14" />;
const arrow = <Icon d="M5 12h14M13 6l6 6-6 6" />;
const search = <Icon d="M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0zM15.2 15.2L20 20" />;

export default function Icons() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", gap: 8 }}>
      <Button leadingIcon={plus}>Add item</Button>
      <Button variant="secondary" trailingIcon={arrow}>
        Continue
      </Button>
      <Button variant="tertiary" leadingIcon={search} trailingIcon={arrow}>
        Filter
      </Button>
    </div>
  );
}
