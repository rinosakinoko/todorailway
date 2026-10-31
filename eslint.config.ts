import js from "@eslint/js";
import globals from "globals";
import tseslint from "typescript-eslint";
import pluginReact from "eslint-plugin-react";
import reactHooks from "eslint-plugin-react-hooks";
import markdown from "@eslint/markdown";
import css from "@eslint/css";

export default tseslint.config(
  //  基本となるJavaScriptの推奨設定
  js.configs.recommended,

  //  TypeScriptの推奨設定
  ...tseslint.configs.recommended,

  //  Reactの推奨設定（Flat Config用）
  pluginReact.configs.flat.recommended,

  //  カスタムのルール・グローバル変数の設定（JS/TS/React用）
  {
    files: ["**/*.{js,mjs,cjs,ts,mts,cts,jsx,tsx}"],
    plugins: { react: pluginReact, "react-hooks": reactHooks },
    languageOptions: {
      globals: {
        ...globals.browser,
      },
    },
    rules: {
      "prefer-const": "warn",
      "react/react-in-jsx-scope": "off",
      "no-unused-vars": [
        "warn",
        { argsIgnorePattern: "^_" }, // 先頭にアンダースコアがついた引数は未使用でも警告しない
      ],
      "@typescript-eslint/no-unused-vars": [
        "warn",
        { argsIgnorePattern: "^_" }, // 先頭にアンダースコアがついた引数は未使用でも警告しない
      ],

      "react-hooks/rules-of-hooks": "error",
      "react-hooks/exhaustive-deps": "warn",
    },
  },

  //  Markdown用の設定
  ...markdown.configs.recommended,

  //  CSS用の設定
  {
    files: ["**/*.css"],
    plugins: { css },
    language: "css/css",
    // ※ @eslint/css にデフォルト推奨設定がある場合（なければ省略可）
    // ...css.configs.recommended,
  },
);
