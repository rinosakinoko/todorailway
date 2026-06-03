type Builtin = Function | Date | Error | RegExp;

export type DeepReadonly<T> = T extends Builtin
  ? T
  : { readonly [Key in keyof T]: DeepReadonly<T[Key]> };

type DeepReadonlyBeta<T> = Readonly<{
  // Tのプロパティをループして、もしプロパティの値がオブジェクトなら再帰的にDeepReadonlyを適用する。プロパティの値がプリミティブであればそのままにする。
  [key in keyof T]: T[key] extends object ? DeepReadonly<T[key]> : T[key];
}>;
