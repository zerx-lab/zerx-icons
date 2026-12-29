import { open, test } from "nsh/test";

test("有名称的图标会被读屏朗读", async () => {
  const app = await open("./App.tsx");
  await app.waitFor("duotone");
  await app.waitFor("label:Folder");
});

// 各层的变换读不到,动画到位、归位与减少动态效果由 crates/nsh 的无头测试证明。
test("动画图标可悬停,也可由按钮控制", async () => {
  const app = await open("./App.tsx", { platform: "macos" });
  for (const style of ["line", "solid", "duotone", "color"]) {
    for (const name of ["folder", "file-disc", "file-apk", "file-check", "folder plus"]) {
      await app.waitFor(`label:${style} ${name}`);
    }
    await app.hover(`label:${style} folder`);
  }
  await app.press("全部播放");
  await app.waitFor("停止");
  await app.press("停止");
  await app.waitFor("全部播放");
});
