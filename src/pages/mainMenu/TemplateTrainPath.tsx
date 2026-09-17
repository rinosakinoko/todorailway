import { t } from "i18next";
import {
  OperationMutation,
  useToDoRailway,
} from "../../backend/useToDoRailway";
import {
  useDraftTemplateTrainPathList,
  useTemplateTrainPathList,
} from "../../backend";
import {
  adjustedTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../utils/trainTypes";
import { Pencil, Trash2 } from "lucide-react";
import GuardedButton from "../../components/GuardedButton";
import { AnimatePresence, motion } from "motion/react";

export function TemplateTrainPath({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  return (
    <article className="flex flex-col gap-5 p-3">
      <button
        onClick={() => {
          mutation.mutate({
            kind: "editNewTemplateTrainPath",
            name: "New Template Train Path",
            train_type: "local",
          });
        }}
      >
        {t("mainMenu.editNewTemplateTrainPath")}
      </button>
      <TemplateTrainPathListDisplay mutation={mutation} />
      <DraftTemplateTrainPathListDisplay />
    </article>
  );
}

function TemplateTrainPathListDisplay({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  const { list, refetch } = useTemplateTrainPathList();
  const { mutTodorailwayDatabase: mutDB } = useToDoRailway();
  if (list === "loading") return <p>Loading...</p>;
  if (list === "error") return <p>Error loading template train path list.</p>;
  return (
    <div>
      <ul className="flex flex-col gap-2">
        <AnimatePresence>
          {list.templateTrainPaths.map((path) => (
            <motion.li
              key={path.templateTrainPathId}
              initial={{ opacity: 0, x: 10 }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0, x: 10 }}
            >
              <p className="flex min-w-80 flex-row items-center justify-start gap-3 rounded-lg bg-gray-700 p-3 text-white transition-transform">
                <span
                  className={`inline-block w-20 rounded-sm p-1 font-bold ${deriveTrainTypeColor(path.trainType)}`}
                >
                  {adjustedTrainTypeForDisplay(path.trainType)}
                </span>
                {path.name}
                {/* <GuardedButton
                  className="rounded-lg bg-gray-600 p-2 transition-transform hover:scale-110 active:scale-95"
                  confirmButtonColor="red"
                  onClick={() =>
                    mutation.mutate({
                      kind: "editRestoreTemplateTrainPath",
                      template_id: path.templateTrainPathId,
                    })
                  }
                >
                  <Pencil size={20} className="text-white/50" />
                </GuardedButton> */}
                <GuardedButton
                  className="rounded-lg bg-gray-600 p-2 transition-transform hover:scale-110 active:scale-95"
                  confirmButtonColor="red"
                  onClick={async () => {
                    await mutDB.deleteTemplateTrainPath(
                      path.templateTrainPathId,
                    );
                    await refetch();
                  }}
                >
                  <Trash2 size={20} className="text-red-500" />
                </GuardedButton>
              </p>
            </motion.li>
          ))}
        </AnimatePresence>
      </ul>
    </div>
  );
}
function DraftTemplateTrainPathListDisplay() {
  const { list, refetch } = useDraftTemplateTrainPathList();
  if (list === "loading") return <p>Loading...</p>;
  if (list === "error") return <p>Error loading template train path list.</p>;
  return (
    <div>
      <ul>
        {list.draftTemplateTrainPaths.map((path) => (
          <li key={path.draftTemplateTrainPathId}>
            {path.name} - {path.trainType}
          </li>
        ))}
      </ul>
    </div>
  );
}
