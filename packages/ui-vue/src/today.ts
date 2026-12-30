import { todayDate, utcTodayDate } from "@zerx-ui/core/date";
import { getCurrentInstance, onMounted, shallowRef, type ShallowRef } from "vue";

/** 今天:服务端与水合的那一次按 UTC 日期,之后换成本地日期。在 `setup` 里调用。 */
export function useToday(): Readonly<ShallowRef<string>> {
  // 水合时 `setup` 执行前 vnode 已经对上了服务端节点。
  const server = typeof window === "undefined" || getCurrentInstance()!.vnode.el !== null;
  const today = shallowRef(server ? utcTodayDate() : todayDate());
  if (server) onMounted(() => (today.value = todayDate()));
  return today;
}
