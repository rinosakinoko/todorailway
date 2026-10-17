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

import { TrainType } from "../../bindings/type";
import { InlineTextEditor, InlineTrainTypeEditor } from "../edit/components";
import { useState } from "react";

export function TemplateTrainPath({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  return (
    <article className="flex flex-col items-center justify-center gap-5 p-3">
      <h2 className="sr-only">{t("mainMenu.templateTrainPaths.pageTitle")}</h2>

      <div className="flex max-w-150 flex-col items-center justify-center gap-3">
        <NewTemplateTrainPathInput mutation={mutation} />
        <div className="flex w-full flex-col items-start justify-center gap-3 md:flex-row">
          <TemplateTrainPathListDisplay mutation={mutation} />
          <DraftTemplateTrainPathListDisplay mutation={mutation} />
        </div>
      </div>
    </article>
  );
}

function NewTemplateTrainPathInput({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  const [newPathInfo, setNewPathInfo] = useState<{
    name: string | null;
    trainType: TrainType;
  }>({ name: null, trainType: "local" });
  const [newNameIsValid, setNewNameIsValid] = useState(true);
  return (
    <div className="w-full rounded-lg border-2 border-gray-700 p-3">
      <div className="flex flex-col items-center justify-center gap-2">
        <p className="flex flex-row gap-2">
          <span>
            <InlineTrainTypeEditor
              exclude={["extra"]}
              defaultTrainType="local"
              onConfirm={(trainType) =>
                setNewPathInfo({ ...newPathInfo, trainType })
              }
            />
          </span>
          <span className="flex flex-col justify-center">
            <InlineTextEditor
              onConfirm={(name) => setNewPathInfo({ ...newPathInfo, name })}
              placeholder={t(
                "mainMenu.templateTrainPaths.typeNewTemplateTrainPathNameHere",
              )}
              placeholderStyle="text-white/80"
              isError={!newNameIsValid}
            />
            {!newNameIsValid && (
              <span className="text-sm text-red-500">
                {t("mainMenu.templateTrainPaths.newTrainPathNameIsNullwarning")}
              </span>
            )}
          </span>
        </p>
        <div>
          <button
            onClick={() => {
              if (!newPathInfo.name || newPathInfo.name.trim() === "") {
                setNewNameIsValid(false);
                return;
              }
              setNewNameIsValid(true);
              mutation.mutate({
                kind: "editNewTemplateTrainPath",
                name: newPathInfo.name,
                train_type: newPathInfo.trainType,
              });
            }}
            className="rounded-md bg-sky-500/50 p-1 transition-transform hover:scale-110 active:scale-95"
            color="sky"
          >
            {t("mainMenu.templateTrainPaths.createNewOne")}
          </button>
        </div>
      </div>
    </div>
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
  if (list.templateTrainPaths.length === 0) return null;
  return (
    <section className="w-full rounded-lg border-2 border-gray-700 p-3">
      <h3 className="p-2 text-center text-sm font-bold text-white/50">
        {t("mainMenu.templateTrainPaths.templateTrainPaths")}
      </h3>
      <ul className="flex flex-col gap-2">
        <AnimatePresence>
          {list.templateTrainPaths.map((path) => (
            <motion.li
              key={path.templateTrainPathId}
              initial={{ opacity: 0, x: 10 }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0, x: 10 }}
            >
              <TemplateTrainPathListItem
                name={path.name}
                trainType={path.trainType}
                deleteFn={async () => {
                  await mutDB.deleteTemplateTrainPath(path.templateTrainPathId);
                  await refetch();
                }}
                editFn={() =>
                  mutation.mutate({
                    kind: "reEditTemplateTrainPath",
                    template_id: path.templateTrainPathId,
                  })
                }
              />
            </motion.li>
          ))}
        </AnimatePresence>
      </ul>
    </section>
  );
}
function DraftTemplateTrainPathListDisplay({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  const { list, refetch } = useDraftTemplateTrainPathList();
  const { mutTodorailwayDatabase: mutDB } = useToDoRailway();
  if (list === "loading") return <p>Loading...</p>;
  if (list === "error") return <p>Error loading template train path list.</p>;
  if (list.draftTemplateTrainPaths.length === 0) return null;
  return (
    <section className="w-full rounded-lg border-2 border-gray-700 p-3">
      <h3 className="p-2 text-center text-sm font-bold text-white/50">
        {t("mainMenu.templateTrainPaths.draftTemplateTrainPaths")}
      </h3>
      <ul className="flex flex-col gap-2">
        <AnimatePresence>
          {list.draftTemplateTrainPaths.map((path) => (
            <motion.li
              key={path.draftTemplateTrainPathId}
              initial={{ opacity: 0, x: 10 }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0, x: 10 }}
            >
              <TemplateTrainPathListItem
                name={path.name}
                trainType={path.trainType}
                deleteFn={async () => {
                  await mutDB.deleteDraftTemplateTrainPath(
                    path.draftTemplateTrainPathId,
                  );
                  await refetch();
                }}
                editFn={() =>
                  mutation.mutate({
                    kind: "editDraftTemplateTrainPath",
                    draft_id: path.draftTemplateTrainPathId,
                  })
                }
              />
            </motion.li>
          ))}
        </AnimatePresence>
      </ul>
    </section>
  );
}

function TemplateTrainPathListItem({
  name,
  trainType,
  deleteFn,
  editFn,
}: {
  trainType: TrainType;
  name: string;
  deleteFn: () => void;
  editFn: () => void;
}) {
  return (
    <div className="flex min-w-80 flex-row items-center justify-between gap-3 rounded-sm bg-gray-700 p-2 text-white transition-transform">
      <p className="flex flex-row items-center justify-center gap-2">
        <span
          className={`inline-block w-20 rounded-sm p-1 font-bold ${deriveTrainTypeColor(trainType)}`}
        >
          {adjustedTrainTypeForDisplay(trainType)}
        </span>
        {name}
      </p>
      <div className="flex flex-row items-center justify-center gap-4">
        <GuardedButton
          className="rounded-lg bg-gray-600 p-2 transition-transform hover:scale-110 active:scale-95"
          confirmButtonColor="sky"
          onClick={editFn}
          confirmMessage={t("mainMenu.editConfirm")}
          cancelButtonLabel={t("cancel")}
          confirmButtonLabel={t("mainMenu.editConfirmButton")}
        >
          <Pencil size={20} className="text-white/50" />
        </GuardedButton>
        <GuardedButton
          className="rounded-lg bg-gray-600 p-2 transition-transform hover:scale-110 active:scale-95"
          confirmButtonColor="red"
          onClick={deleteFn}
          confirmMessage={t("mainMenu.deleteParmanentConfirm")}
          cancelButtonLabel={t("cancel")}
          confirmButtonLabel={t("delete")}
        >
          <Trash2 size={20} className="text-red-500" />
        </GuardedButton>
      </div>
    </div>
  );
}
