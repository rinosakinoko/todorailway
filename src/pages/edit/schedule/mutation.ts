// import { useMutation } from "@tanstack/react-query";
// import {
//   EditCommandForm,
//   OperationInfo,
//   ScheduleEditCommandForm,
//   TaskEditCommandForm,
//   TimelineElementEditCommandForm,
//   TrainPathEditCommandForm,
// } from "../../../bindings/contracts";

// function genScheduleMutator(mutation: Mutation): ScheduleMutator {
//   // 学習メモ：mutateAsyncを使うことで、mutateの完了を待つことができるようになります。
//   const mutate = async (
//     command: ScheduleEditCommandForm,
//     option?: MutationCustomizeOptions,
//   ) => {
//     await mutation.mutateAsync({ kind: "schedule", detail: command }, option);
//   };

//   return {

//   };
// }

// type ScheduleMutator = Record<
//   ScheduleEditCommandForm["kind"],
//   (args: unknown) => Promise<void>
// >;
// type TrainPathMutator = Record<
//   TrainPathEditCommandForm["kind"],
//   (args: unknown) => Promise<void>
// >;
// type TaskMutator = Record<
//   TaskEditCommandForm["kind"],
//   (args: unknown) => Promise<void>
// >;
// type TimelineElementMutator = Record<
//   TimelineElementEditCommandForm["kind"],
//   (args: unknown) => Promise<void>
// >;

// type Mutation = ReturnType<
//   typeof useMutation<OperationInfo, unknown, EditCommandForm>
// >;

// export type MutationCustomizeOptions = Parameters<Mutation["mutate"]>[1];
// export type Mutator<
//   F extends
//     | ScheduleEditCommandForm
//     | TrainPathEditCommandForm
//     | TaskEditCommandForm
//     | TimelineElementEditCommandForm,
// > = (command: F, option?: MutationCustomizeOptions) => Promise<void>;
