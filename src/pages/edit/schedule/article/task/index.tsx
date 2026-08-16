// import { t } from "i18next";
// import { Mutator, TaskEditView, warningsIncludes } from "../..";
// import {
//   DraftTaskWarning,
//   TaskEditCommandForm,
// } from "../../../../../bindings/contracts";
// import { InlineTextEditor } from "../../../components";
// import { OpenFoldState } from "../../../components/sortable";
// import FoldableItems from "../../../components/foldable";

// export default function Task({
//   view,
//   mutateTask,
//   warnings,
//   dragHandle,
//   openFoldState,
// }: {
//   view: TaskEditView;
//   mutateTask: Mutator<TaskEditCommandForm>;
//   warnings: DraftTaskWarning[];
//   dragHandle: React.ReactNode;
//   openFoldState: OpenFoldState;
// }) {
//   return (
//     <section>
//       <FoldableItems openFoldState={openFoldState}>
//         {(btn) => {
//           return [
//             <header>
//               {dragHandle}

//               <InlineTextEditor
//                 defaultValue={view.title || undefined}
//                 onConfirm={(title) => {
//                   mutateTask({ kind: "setTitle", title });
//                 }}
//                 placeholder={t("edit.schedule.task.titlePlaceholder")}
//               />
//               {btn}
//             </header>,
//             <article>
//               {warningsIncludes(warnings, "notTitled") && (
//                 <p>{t("edit.schedule.task.warning.notTitled")}</p>
//               )}
//             </article>,
//           ];
//         }}
//       </FoldableItems>
//     </section>
//   );
// }
