// 过滤由使用者做:菜单只管渲染出来的行。和 React 版的三个辅助函数行为一致。

/** 不区分大小写的包含匹配,保持原顺序。 */
export function filterByQuery(items: readonly string[], query: string): readonly string[] {
  const needle = query.trim().toLowerCase();
  return needle ? items.filter((item) => item.toLowerCase().includes(needle)) : items;
}

/** 查询非空且与任何标签都不完全相同时,可以由它新建一项。 */
export function canCreate(query: string, labels: readonly string[]): boolean {
  const needle = query.trim().toLowerCase();
  return needle !== "" && labels.every((label) => label.toLowerCase() !== needle);
}

export function createItemLabel(query: string): string {
  return `Create “${query.trim()}”`;
}
