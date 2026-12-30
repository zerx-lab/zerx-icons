import { Icon, InputField, InputGroup } from "zerx-ui-nsh";

const search = "M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0zM15.2 15.2L20 20";

export default function Basic() {
  return (
    <InputGroup>
      <InputField label="Search" placeholder="Search teamspaces…" icon={<Icon d={search} />} />
    </InputGroup>
  );
}
