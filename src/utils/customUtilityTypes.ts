type Builtin = Function | Date | Error | RegExp;

export type DeepReadonly<T> = T extends Builtin
  ? T
  : { readonly [key in keyof T]: DeepReadonly<T[key]> };
