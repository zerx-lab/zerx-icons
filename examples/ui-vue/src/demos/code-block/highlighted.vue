<script setup lang="ts">
import { CodeBlock } from "@zerx-ui/vue";

const tsx = `const [count, setCount] = useState(0);
return <Button onClick={() => setCount(count + 1)}>{count}</Button>;`;

const rust = `fn total(items: &[u32]) -> u32 {
    // Sum without overflow checks.
    items.iter().copied().sum()
}`;

const bash = `git switch -c fix/tokens
bun run check && git commit -m "fix: tokens for $USER" # done`;
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 480px">
    <CodeBlock :code="tsx" language="tsx" />
    <CodeBlock :code="rust" language="rust" />
    <CodeBlock :code="bash" language="bash" />
  </div>
</template>
