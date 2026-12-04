import { createRequire } from "node:module";
import { homedir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const prefix =
  process.env.RICEMATH_JS_TOOLS ?? path.join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(path.join(prefix, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const root = fileURLToPath(new URL(".", import.meta.url));
const program = ts.createProgram(
  ["src/engine.ts", "src/functions.ts", "tests/dispatch.test.ts"].map((name) =>
    path.join(root, name),
  ),
  {
    ...ts.getParsedCommandLineOfConfigFile(
      path.join(root, "tsconfig.json"),
      {},
      { ...ts.sys, onUnRecoverableConfigFileDiagnostic: () => {} },
    ).options,
    types: ["node"],
    typeRoots: [path.join(prefix, "node_modules/@types")],
  },
);
export default tseslint.config({
  files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parserOptions: { programs: [program], tsconfigRootDir: root } },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
