import { ScheduleEditView } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";

import {
  EditCommandForm,
  OperationInfo,
  ScheduleEditCommandForm,
  TaskEditCommandForm,
  TimelineElementEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../bindings/contracts";

import { useMutation } from "@tanstack/react-query";
import ScheduleArticle from "./article";
import ScheduleHeader from "./header";
import { useScheduleEditSessionInfo } from "../editInfoStore";

export default function Schedule({ mutation }: { mutation: EditMutation }) {
  const [view, warnings] = useScheduleEditSessionInfo((info) => [
    info.view,
    info.warnings,
  ]);
  const mutateSchedule: Mutator<ScheduleEditCommandForm> = async (
    command: ScheduleEditCommandForm,
    option?: MutationCustomizeOptions,
  ) => {
    // 学習メモ：mutateAsyncを使うことで、mutateの完了を待つことができるようになります。
    await mutation.mutateAsync({ kind: "schedule", detail: command }, option);
  };

  return (
    <>
      <section className="glass p-5">
        <ScheduleHeader
          mutation={mutation}
          mutateSchedule={mutateSchedule}
          view={view}
          warnings={warnings}
        />
        <ScheduleArticle
          mutateSchedule={mutateSchedule}
          view={view}
          warnings={warnings}
        />
      </section>
      <section>
        {warnings.map((warning, index) => (
          <p key={index}>{JSON.stringify(warning)}</p>
        ))}
      </section>
    </>
  );
}

export type TrainPathOrSpaceTimeEditView =
  ScheduleEditView["view"]["trainPaths"][number];
export type TaskEditView = ScheduleEditView["view"]["tasks"][number];
export type MutationCustomizeOptions = Parameters<
  ReturnType<
    typeof useMutation<OperationInfo, unknown, EditCommandForm>
  >["mutate"]
>[1];
export type Mutator<
  F extends
    | ScheduleEditCommandForm
    | TrainPathEditCommandForm
    | TaskEditCommandForm
    | TimelineElementEditCommandForm,
> = (command: F, option?: MutationCustomizeOptions) => Promise<void>;

export function warningsIncludes<W extends { kind: string }>(
  warnings: W[],
  kind: W["kind"],
): boolean {
  return warnings.some((w) => w.kind === kind);
}
