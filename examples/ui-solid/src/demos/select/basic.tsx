import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/solid";

export default function Basic() {
  return (
    // 触发器靠上放,弹层在示例高度内向下展开。
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "248px" }}>
      <Select>
        <SelectTrigger aria-label="Fruit" placeholder="Pick a fruit" style={{ width: "200px" }} />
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
