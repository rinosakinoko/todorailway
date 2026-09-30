useMutation の mutate がエラーを返したときの処理（トースト通知の表示、エラー画面への遷移など）は、「そのエラー処理がアプリ全体で共通か、それともその画面特有か」によって適切な記述場所が変わります。
主に以下の3つのパターンがあります。

## 1. useMutation のオプションに書く（推奨・基本）

その画面固有の処理（例：入力フォームの下にエラー文を出したい、特定の画面でトーストを出したい）の場合、useMutation の定義時に onError を記述するのが最も一般的です。

```typescript
const mutation = useMutation({
  mutationFn: updateUser,
  onError: (error) => {
    // ここにエラー処理を記述
    console.error("更新に失敗しました:", error);
    toast.error("データの更新に失敗しました。");
  },
});
// 呼ぶときはシンプル
mutation.mutate(formData);
```

## 2. mutate の引数に書く（コンポーネントのイベントハンドラ内）

ボタンをクリックした瞬間（イベントハンドラ内）で、その関数内にあるローカル変数を使いたい場合や、ダイアログを閉じるなどのUI処理と連動させたい場合に適しています。

```typescript
const mutation = useMutation({ mutationFn: updateUser });
const handleSubmit = () => {
  mutation.mutate(formData, {
    onError: (error) => {
      // 呼び出し側（ここ）でエラー処理を記述
      toast.error(`エラーが発生しました: ${error.message}`);
    },
  });
};
```

※注意: useMutation 側と mutate 側の両方に onError を書いた場合、mutate 側の onError が先に実行され、その後 useMutation 側の onError が実行されます。

## 3. QueryClient のデフォルト設定に書く（グローバル共通）

「認証エラー（401）なら一律でログイン画面に飛ばす」「500エラーなら一律でシステムエラー画面を出す」といった、アプリ全体で共通のエラーハンドリングを行いたい場合です。

```typescript
// main.tsx や App.tsx など
const queryClient = new QueryClient({
  mutationCache: new MutationCache({
    onError: (error) => {
      // アプリ全体で共通のエラー処理
      toast.error("サーバーとの通信に失敗しました。");
    },
  }),
});
```

---

## 例外：try-catch を使いたい場合

もし非同期処理の完了を await で待ち、慣れ親しんだ try-catch 構文でエラーを捕まえたい場合は、mutate ではなく mutateAsync を使用します。

````typescript
const mutation = useMutation({ mutationFn: updateUser });
const handleSubmit = async () => {
try {
await mutation.mutateAsync(formData);
// 成功時の処理
} catch (error) {
// try-catchでエラーを捕捉
console.error("エラーをキャッチしました:", error);
}
};
```

---

実装したいエラー処理の具体的な内容に合わせて選んでみてください。
もしよろしければ、次のステップに向けて教えていただけますか？

- 今回行いたいエラー処理は、具体的にどのような操作（トースト表示、画面遷移、入力欄への赤文字表示など）ですか？
- そのエラー処理は、アプリ内の他の通信でも同じように使い回したいですか？
````

## ルーティングを使わない状態駆動UIにおいて、致命的エラーで画面全体をロック・切り替える方法は2つあります。

## ① React Error Boundary（推奨・最も堅牢）

通信エラーだけでなく、UIのバグやクラッシュもまとめてキャッチして画面全体を上書きする手法です。

1.  エラーを投げるフックを作る:

const useThrowError = () => {
const [, setState] = useState();
return (error: unknown) => setState(() => { throw error; });
};

2.  TanStack Queryで検知して投げる:
    MutationCache の onError 内で System エラーを検知し、上記フックで上に投げます。
3.  最上位を ErrorBoundary で囲む:
    アプリのルート（App.tsx）を囲み、エラー時に専用の全画面コンポーネントを表示します。

---

## ② グローバルState（直感的・状態管理に統合）

エラーを「アプリの1つの状態（State）」として扱い、既存のパターンマッチに組み込む手法です。

1.  共通のストア（ZustandやContext）を用意:
    fatalError 状態と、それを更新する関数を作ります。
2.  TanStack Queryで状態を更新:
    MutationCache の onError 内で、エラーをストアに格納します。
3.  パターンマッチの最優先ルートに差し込む:
    既存の画面分岐（switch 文など）の一番最初でエラーをチェックします。

if (fatalError) return <GlobalErrorView error={fatalError} />;
switch (backendData.status) { ... }

---

- UIバグも含めて安全弁を作りたい → ① Error Boundary
- 既存の状態遷移図（ステートマシン）に綺麗に組み込みたい → ② グローバルState

もしどちらかの実装コードをより詳細に削ぎ落として見たい場合は、選んだ方を教えてください！
