# typescrpit と array

TypeScriptで配列の範囲外（要素がないインデックス）にアクセスした場合、実行時にはエラーにならず undefined が返ってきますが、デフォルト設定では型定義が undefined にならないため、バグの原因になります

## 解決策

tsconfig.json に設定を追加すると、配列アクセス時の型が自動的に T | undefined（要素の型 または undefined）になるよ！

**必ずONにしよう！！必ずONにしよう！！もう一度いいます、必ずONにしよう！！**
これのせいでデバックに数時間溶かしたからなぁっ！！！！

```json
// tsconfig.json
{
  "compilerOptions": {
    "noUncheckedIndexedAccess": true
  }
}
```

## 毎回の`undefined`チェックを避けるコツ

### `filter`で型ガードを使う

```typescript
const ids: (string | undefined)[] = ["user1", undefined, "user3"];

// ❌ これだと型は (string | undefined)[] のまま...
const cleanIds = ids.filter(Boolean);

// ⭕️ こう書けば、型が自動的に string[] に綺麗に絞り込まれる！
const safeIds = ids.filter((id): id is string => !!id);
```

### ループ処理は`map`や`forEach`あるいは`for of`で行う！

```typescript
// ❌ インデックスアクセスは毎回 undefined を疑われる
for (let i = 0; i < array.length; i++) {
  const item = array[i];
  if (item) { ... }
}

// ⭕️ mapやfor...ofを使えば、最初から undefined なしの綺麗な型でループできる
for (const item of array) {
  console.log(item); // 100% string型として安全に使える！
}

```

## おまけ

### 1. 早期リターンとuseHook

Reactのレンだー関数内に定義してあるフックは、「いかなる理由があろうと必ずすべてが実行されなければならない」。

```tsx
// だめー！
function WrongComponent() {
  const list = useList();
  const item = list.at(5);

  // useStateがまだ実行されていないのに早期リターン...
  if (!item) return <p>Item not found</p>;

  // 実行時エラー！！！
  const [localItem, setLocalItem] = useState(item ? [...item] : []);

  return <p>{item.name}</p>;
}

// おっけー！
function CorrectComponent() {
  const list = useList();
  const item = list.at(5);

  const [localItem, setLocalItem] = useState(item ? [...item] : []);

  // すべてのフックを呼び出してからリターン！！
  if (!item) return <p>Item not found</p>;
  return <p>{item.name}</p>;
}
```

### `at()`

JavaScript/TypeScriptの組み込みメソッドである .at() を使うと、マイナスのインデックスを指定して末尾から要素を取得できるよ。

上記コンパイラオプションをオンにしないと、こちらも型推論が`undefined`なしのものになるので注意！

```typescript
const array: string[] = ["apple", "banana", "pinapple"];
const item = array.at(-2);

console.log(item); // "banana"
```
