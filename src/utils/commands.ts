type CommandLike = { kind: string };
export const findByKind = <C extends CommandLike>(
  commands: readonly C[],
  kind: C["kind"],
): C | undefined => commands.find((cmd) => cmd.kind === kind);

export const hasKind = <C extends CommandLike>(
  commands: readonly C[],
  kind: C["kind"],
): boolean => commands.some((cmd) => cmd.kind === kind);
