// 特效的名称、关键词与参数,由 Bun 宏在打包时内联;着色器直接从 packages/core/effects 引入。
import { type Effect, type EffectParam, loadEffects, STAGE_PARAMS } from "../compiler/effects.ts";

/** 参数在面板里的分组;`pattern` 是特效自己的。 */
export type ParamGroup = (typeof STAGE_PARAMS)[number]["group"] | "pattern";
export interface PanelParam extends EffectParam {
  group: ParamGroup;
}
export interface EffectInfo extends Pick<Effect["meta"], "title" | "group" | "tags"> {
  name: string;
  params: PanelParam[];
}

export async function effectInfo(): Promise<EffectInfo[]> {
  return (await loadEffects()).map(({ name, params, meta: { title, group, tags } }) => ({
    name,
    title,
    group,
    tags,
    params: params.map((param, index) => ({ ...param, group: STAGE_PARAMS[index]?.group ?? "pattern" })),
  }));
}
/** 每个特效都有的参数。 */
export function stageParams(): PanelParam[] {
  return [...STAGE_PARAMS];
}
