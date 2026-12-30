import { createContext } from "react";

/** 当前所在表面的级别,页面本身是 1。弹层把抬高后的级别传给子树。 */
export const SurfaceContext = createContext(1);
