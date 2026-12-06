import { createRequire } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const prefix = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(prefix, "package.json"));
const tseslint = require("typescript-eslint");
const typescript = require("typescript");
const root = fileURLToPath(new URL(".", import.meta.url));
const config = typescript.readConfigFile(join(root, "tsconfig.json"), typescript.sys.readFile);
const parsed = typescript.parseJsonConfigFileContent(config.config, typescript.sys, root);

export default tseslint.config({
  files: ["src/**/*.ts", "tests/**/*.ts"],
  basePath: fileURLToPath(new URL(".", import.meta.url)),
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: {
    parserOptions: {
      programs: [
        typescript.createProgram({
          rootNames: typescript.sys.readDirectory(root, [".ts"]),
          options: {
            ...parsed.options,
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
