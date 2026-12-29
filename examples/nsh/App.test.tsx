import { open, test } from "nsh/test";

test("有名称的图标会被读屏朗读", async () => {
  const app = await open("./App.tsx");
  await app.waitFor("duotone");
  await app.waitFor("label:Folder");
});
