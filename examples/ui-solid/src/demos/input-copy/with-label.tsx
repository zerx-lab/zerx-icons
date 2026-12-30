import { InputCopy } from "@zerx-ui/solid";

export default function WithLabel() {
  return (
    <div style={{ width: "288px", "max-width": "100%" }}>
      <InputCopy label="Install command" value="npm i ../zerx-ui/dist/ui-core.tgz ../zerx-ui/dist/ui-react.tgz" />
    </div>
  );
}
