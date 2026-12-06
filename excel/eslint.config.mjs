import { createRequire } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const prefix = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(prefix, "package.json"));
const tseslint = require("typescript-eslint");
const typescript = require("typescript");

export default tseslint.config({
  files: ["src/**/*.ts", "tests/**/*.ts"],
  basePath: fileURLToPath(new URL(".", import.meta.url)),
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: {
    parserOptions: {
      programs: [
        typescript.createProgram({
          rootNames: typescript.sys.readDirectory(fileURLToPath(new URL(".", import.meta.url)), [".ts"]),
          options: {
            ...typescript.readConfigFile(fileURLToPath(new URL("tsconfig.json", import.meta.url)), typescript.sys.readFile).config.compilerOptions,
            ...typescript.parseJsonConfigFileContent(
              typescript.readConfigFile(fileURLToPath(new URL("tsconfig.json", import.meta.url)), typescript.sys.readFile).config,
              typescript.sys,
              fileURLToPath(new URL(".", import.meta.url)),
            ).options,
            types: ["node"],
            typeRoots: [join(prefix, "node_modules/@types")],
          },
        }),
      ],
    },
  },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
