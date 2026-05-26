import { DispatchSessionInfo, OperationInfo } from "../bindings/contracts";

type Command = {
  kind:
    | OperationInfo["availableCommands"][number]["kind"]
    | DispatchSessionInfo["availableCommands"][number]["kind"];
};

export const findByKind = <C extends Command, K extends C["kind"]>(
  commands: readonly C[],
  kind: K,
): Extract<C, { kind: K }> | undefined =>
  commands.find((cmd): cmd is Extract<C, { kind: K }> => cmd.kind === kind);

export const hasKind = <C extends Command, K extends C["kind"]>(
  commands: readonly C[],
  kind: K,
): boolean => commands.some((cmd) => cmd.kind === kind);
