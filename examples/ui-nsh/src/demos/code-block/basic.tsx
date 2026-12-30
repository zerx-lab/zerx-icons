import { View } from "nsh";
import { CodeBlock } from "zerx-ui-nsh";

const code = `export function Greeting({ name }: { name: string }) {
  return <p className="greeting">Hello, {name}!</p>;
}`;

export default function Basic() {
  return (
    <View class="w-120 max-w-full gap-3">
      <CodeBlock code={code} language="tsx" />
      <CodeBlock code={code} language="tsx" title="greeting.tsx" lineNumbers />
    </View>
  );
}
