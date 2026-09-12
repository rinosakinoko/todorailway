type Builtin = Function | Date | Error | RegExp;

export type DeepReadonly<T> = T extends Builtin
  ? T
  : { readonly [Key in keyof T]: DeepReadonly<T[Key]> };

export type DeepMutable<T> = T extends Builtin
  ? T
  : { -readonly [Key in keyof T]: DeepMutable<T[Key]> };
export type Mutable<T> = T extends Builtin
  ? T
  : { -readonly [Key in keyof T]: T[Key] };
