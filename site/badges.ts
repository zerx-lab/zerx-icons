// 打包时执行:页面只得到徽标数据,不带校验代码。
import { BADGES as source } from "../compiler/badges.ts";

export const BADGES = () => source.map((badge) => ({ ...badge }));
