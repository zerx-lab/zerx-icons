/** 属性函数的返回值:HTML 原样的属性名,框架包按需改大小写。 */
// 用类型别名而不是 interface:只有别名能赋给框架要的 `Record<string, unknown>`。
export type Attrs = {
  class?: string;
  id?: string;
  role?: string;
  type?: "button" | "submit" | "reset";
  tabindex?: number;
  disabled?: boolean;
  [key: `data-${string}`]: string | undefined;
  [key: `aria-${string}`]: string | undefined;
};

/** 布尔型 `data-*`:开是空字符串,关是不写。 */
export function flag(on: boolean | undefined): "" | undefined {
  return on ? "" : undefined;
}

export function cx(...names: (string | false | null | undefined)[]): string {
  let result = "";
  for (const name of names) {
    if (name) result = result ? `${result} ${name}` : name;
  }
  return result;
}
