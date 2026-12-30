import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/react";

export default function Basic() {
  return (
    // 触发器靠上放,弹层在示例高度内向下展开。
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 248 }}>
      <Select>
        <SelectTrigger aria-label="Fruit" placeholder="Pick a fruit" style={{ width: 200 }} />
        <SelectContent>
          <SelectItem value="apple" label="Apple" />
          <SelectItem value="banana" label="Banana" />
          <SelectItem value="cherry" label="Cherry" />
          <SelectItem value="mango" label="Mango" />
          <SelectItem value="pear" label="Pear" />
        </SelectContent>
      </Select>
    </div>
  );
}
