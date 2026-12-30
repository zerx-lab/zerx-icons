import { Button } from "@zerx-ui/solid";

function Icon(props: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d={props.d} />
    </svg>
  );
}

const PLUS = "M12 5v14M5 12h14";
const ARROW = "M5 12h14M13 6l6 6-6 6";
const SEARCH = "M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0zM15.2 15.2L20 20";

export default function Icons() {
  return (
    <div style={{ display: "flex", "flex-wrap": "wrap", gap: "8px" }}>
      <Button leadingIcon={<Icon d={PLUS} />}>Add item</Button>
      <Button variant="secondary" trailingIcon={<Icon d={ARROW} />}>
        Continue
      </Button>
      <Button variant="tertiary" leadingIcon={<Icon d={SEARCH} />} trailingIcon={<Icon d={ARROW} />}>
        Filter
      </Button>
    </div>
  );
}
