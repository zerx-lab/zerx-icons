/**
 * 行为的统一形状。`root` 由框架渲染,行为不增删框架渲染的节点。
 * `update` 传完整的新配置,不做合并。
 */
export interface Behavior<O> {
  update(options: O): void;
  destroy(): void;
}

export type BehaviorFactory<E extends Element, O, H extends Behavior<O> = Behavior<O>> = (
  root: E,
  options: O,
) => H;
