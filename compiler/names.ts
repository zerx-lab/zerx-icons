/** 各框架里的导出名:`file-image` → `FileImage`。官网在浏览器里也要用,所以单独成文件。 */
export const pascalCase = (name: string) => name.replace(/(?:^|-)([a-z0-9])/g, (_, first: string) => first.toUpperCase());
