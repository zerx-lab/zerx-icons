import { View } from "nsh";
import { CodeBlock } from "zerx-ui-nsh";

const tsx = `const [count, setCount] = useState(0);
return <Button onClick={() => setCount(count + 1)}>{count}</Button>;`;

const rust = `fn total(items: &[u32]) -> u32 {
    // Sum without overflow checks.
    items.iter().copied().sum()
}`;

const bash = `git switch -c fix/tokens
bun run check && git commit -m "fix: tokens for $USER" # done`;

export default function Highlighted() {
  return (
    <View class="w-120 max-w-full gap-3">
      <CodeBlock code={tsx} language="tsx" />
      <CodeBlock code={rust} language="rust" />
      <CodeBlock code={bash} language="bash" />
    </View>
  );
}
