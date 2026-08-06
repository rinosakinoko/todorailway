TypeScript + Reactのプロジェクトで国際化（i18n: Internationalization）を導入する際、最も標準的かつ強力なライブラリは **`react-i18next`**（内部で`i18next`を使用）です。

型安全性、開発効率、コンポーネントとの親和性のバランスが非常に優れているため、実務でもファーストチョイスとなります。

---

## 1. 全体像とアーキテクチャ

i18nを導入する仕組みは、基本的に以下の3つの要素で構成されます。

1. **翻訳ファイルの管理**: 言語ごとのJSONファイル（`ja.json`, `en.json` など）を用意する。
2. **i18nインスタンスの初期化**: `i18next`を初期化し、Reactアプリケーションのルートで読み込む。
3. **フック経由での呼び出し**: コンポーネント内で `useTranslation` フックを使って文字列を描画する。

---

## 2. 実装の基本ステップ

### 手順1: ライブラリのインストール

```bash
npm install i18next react-i18next i18next-browser-languagedetector

```

_(※言語の自動判定を行うために `i18next-browser-languagedetector` も含めるのが一般的です)_

---

### 手順2: 翻訳ファイルの作成

`src/locales/` 配下に言語ごとのJSONを配置します。

`src/locales/ja.json`:

```json
{
  "welcome": "ようこそ、{{name}}さん！",
  "auth": {
    "login": "ログイン",
    "logout": "ログアウト"
  }
}
```

`src/locales/en.json`:

```json
{
  "welcome": "Welcome, {{name}}!",
  "auth": {
    "login": "Log In",
    "logout": "Log Out"
  }
}
```

---

### 手順3: i18nの初期化と「型定義」の設定

TypeScriptでi18nを扱う際、**「存在しないキーを指定した時にコンパイルエラーを出す」「補完を効かせる」** 設定が必須です。

`src/i18n.ts`:

```typescript
import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import LanguageDetector from "i18next-browser-languagedetector";

import ja from "./locales/ja.json";
import en from "./locales/en.json";

export const defaultNS = "translation";
export const resources = {
  ja: { translation: ja },
  en: { translation: en },
} as const;

i18n
  .use(LanguageDetector)
  .use(initReactI18next)
  .init({
    resources,
    fallbackLng: "ja",
    interpolation: {
      escapeValue: false, // ReactはデフォルトでXSS対策がされているため不要
    },
  });

export default i18n;
```

`src/react-i18next.d.ts` （型の自動自動補完用）:

```typescript
import "react-i18next";
import { resources, defaultNS } from "./i18n";

declare module "react-i18next" {
  interface CustomTypeOptions {
    defaultNS: typeof defaultNS;
    resources: typeof resources.ja; // ja.jsonの型を基準にする
  }
}
```

---

### 手順4: Reactコンポーネントでの使用

エントリーポイント（`main.tsx` または `App.tsx`）で `import './i18n';` を読み込んだ上で、コンポーネント内で使用します。

`src/components/UserProfile.tsx`:

```tsx
import React from "react";
import { useTranslation } from "react-i18next";

export const UserProfile: React.FC<{ name: string }> = ({ name }) => {
  const { t, i18n } = useTranslation();

  const toggleLanguage = () => {
    const nextLng = i18n.language === "ja" ? "en" : "ja";
    i18n.changeLanguage(nextLng);
  };

  return (
    <div>
      {/* 型補完が効き、キーが存在しない場合はTSエラーになる */}
      <h1>{t("welcome", { name })}</h1>

      <button onClick={toggleLanguage}>
        {t("auth.login")} ({i18n.language.toUpperCase()})
      </button>
    </div>
  );
};
```

---

## 3. ⚠️ アンチパターン（よくある危険な設計）

i18nの導入において、後から保守不能に陥りがちなパターンとその対比です 💡

| アンチパターン ❌                                      | なぜダメなのか？                                                                   | アンチテーゼ（推奨アプローチ） ⭕                                                            |
| ------------------------------------------------------ | ---------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| **単一の巨大な `translation.json` にすべてを突っ込む** | アプリが大きくなるとキーが重複したり、使われていないキーが放置されてカオス化する。 | **機能やページ単位でNamespace（ファイル）を分割する。** (`auth.json`, `dashboard.json` など) |

| **文字列の動的生成・結合を行う**<br>

<br>`t('status_' + status)` | TypeScriptの型チェックが効かなくなり、リファクタリング時に参照切れに気づけない。また、言語ごとに語順が異なるため翻訳が崩れる。 | **完全なキー名を渡すか、変数はプレースホルダー機能を使う。**<br>

<br>`t('status.active')` や `t('welcome', { name })` |
| **コンポーネント外部の定数ファイルで `t()` を実行する** | アプリ起動時に評価されてしまい、言語切替時に画面がリアルタイムに再描画されない。 | **定数側は「キー文字列」だけを保持し、レンダリング時にコンポーネント内で `t(key)` を通す。** |
| **型定義（`react-i18next.d.ts`）をサボる** | 誤字があってもビルドが通り、実行時に画面に `auth.loginn` のような生のキーが表示される事故が起きる。 | **初期段階で必ず型アサーションを設定し、厳格に型付けする。** |

---

## 4. 押さえておくべき主要機能

- **プレースホルダー（変数埋め込み）**: `"hello": "Hello {{name}}"`
- **複数形対応 (Pluralization)**: JSONに `count` プロパティ用のキーを設けることで、自動的に単数形/複数形を切り替えてくれます。
- **リッチテキスト対応 (`<Trans>` コンポーネント)**: 翻訳テキストの中に `<a>` タグや `<b>` タグなどのReactコンポーネントを埋め込みたい場合に使用します。
