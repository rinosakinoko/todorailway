# React注意点

## `||`や`&&`は`boolean`が非表示であるReactだから成り立つ。

```typescript
// ❌️ defaultValueがundefinedでなくても、trueが""に変換されて常時""になる
const [text, setText] = useState<string>(defaultValue || "");

// ⭕️ defaultValueがundefinedなら""、そうでないならdefaultValueの値
const [text, setText] = useState<string>(defaultValue ?? "");
```
