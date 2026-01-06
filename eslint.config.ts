import eslint from "@eslint/js";
import { config, configs } from "typescript-eslint";

// eslint-disable-next-line @typescript-eslint/no-deprecated -- defineConfig not yet exported from typescript-eslint
export default config(
  eslint.configs.recommended,
  ...configs.strictTypeChecked,
  ...configs.stylisticTypeChecked,
  {
    languageOptions: {
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
      },
    },
  },
  {
    ignores: ["node_modules/**", "data/**", "docs/**", "reports/**"],
  }
);
