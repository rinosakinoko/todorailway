import { AnimatePresence, motion } from "motion/react";

import { useToDoRailway } from "../../../backend/useToDoRailway";

import { TrainType } from "../../../bindings/type";
import {
  DraftTemplateTrainPathList,
  DraftTemplateTrainPathSummary,
  TemplateTrainPathList,
  TemplateTrainPathSummary,
} from "../../../bindings/contracts";
import { secToMin } from "../../../utils/time";
import {
  deriveTrainTypeColor,
  adjustedTrainTypeForDisplay,
} from "../../../utils/trainTypes";
import { DrawerControls } from "../../../components/PageWithDrawer";
import {
  useDraftTemplateTrainPathView,
  useTemplateTrainPathView,
} from "../../../backend/fetchData";

export function TemplateTrainPathListDisplay({
  drawerControls: { closeDrawer, openDrawer, id: drawerOwnerId, isOpen },
  draftList,
  pathList,
  refetch,
}: {
  drawerControls: DrawerControls;
  draftList: DraftTemplateTrainPathList;
  pathList: TemplateTrainPathList;
  refetch: () => Promise<void>;
}) {
  const { mutTodorailwayDatabase } = useToDoRailway();

  const listNotBeingEdited = pathList.templateTrainPaths.filter(
    (p) =>
      !draftList.draftTemplateTrainPaths
        .map((d) => d.templateTrainPathIdSource)
        .includes(p.templateTrainPathId),
  );

  return (
    <ul className="flex w-full flex-col items-center gap-8">
      <AnimatePresence>
        {[...listNotBeingEdited, ...draftList.draftTemplateTrainPaths].map(
          (p) => {
            const path = standarizePath(p);

            return (
              <TemplateTrainPathListItem
                key={path.key}
                path={path}
                selectedPathId={drawerOwnerId}
                drawerIsOpen={isOpen}
                onClick={() => {
                  openDrawer(
                    path.key,
                    <TemplateTrainPathDrawerContent
                      path={path}
                      deleteFn={async () => {
                        if (path.kind === "draftTemplateTrainPath") {
                          await mutTodorailwayDatabase.deleteDraftTemplateTrainPath(
                            path.draftTemplateTrainPathId,
                          );
                        } else {
                          await mutTodorailwayDatabase.deleteTemplateTrainPath(
                            path.templateTrainPathId,
                          );
                        }
                        await refetch();
                        closeDrawer();
                      }}
                    />,
                  );
                }}
              />
            );
          },
        )}
      </AnimatePresence>
    </ul>
  );
}

function TemplateTrainPathListItem({
  path,
  selectedPathId,
  drawerIsOpen,
  onClick,
}: {
  path: StandardizedPath;
  selectedPathId: string | null;
  onClick: () => void;
  drawerIsOpen: boolean;
}) {
  return (
    <motion.li
      className="flex w-full justify-center"
      key={path.key}
      initial={{ opacity: 0, x: 10 }}
      animate={{ opacity: 1, x: 0 }}
      exit={{ opacity: 0, width: 0, transition: { duration: 0.5 } }}
    >
      <button
        className={`flex w-full max-w-120 flex-row items-end justify-between rounded-md bg-mist-800 p-4 transition-all hover:scale-105 hover:bg-mist-700 active:scale-95 ${
          selectedPathId !== path.key && drawerIsOpen
            ? "opacity-30"
            : "opacity-100"
        }`}
        onClick={onClick}
      >
        <article className="flex w-full flex-row items-center justify-between">
          <div className="flex flex-row items-center gap-4">
            <p
              className={`${deriveTrainTypeColor(path.trainType)} w-20 rounded-sm p-1 font-bold`}
            >
              {adjustedTrainTypeForDisplay(path.trainType)}
            </p>
            <h3 className="line-clamp-1 max-w-3/5 text-xl font-bold text-ellipsis">
              {path.name}
            </h3>
          </div>
          <p className="w-full max-w-1/4 text-right text-nowrap">
            {path.kind === "templateTrainPath" ? (
              <>
                <span className="text-2xl font-bold">
                  {secToMin(path.cachedDurationSec)}
                </span>
                <span className="text-mist-400">分</span>
              </>
            ) : (
              <span className="rounded-md border-2 border-yellow-600/50 bg-yellow-700/50 p-2 text-yellow-400">
                編集中
              </span>
            )}
          </p>
        </article>
      </button>
    </motion.li>
  );
}

type StandardizedPath = {
  key: string;
  name: string;
  trainType: TrainType;
} & (
  | {
      kind: "templateTrainPath";
      templateTrainPathId: string;
      cachedDurationSec: number;
    }
  | { kind: "draftTemplateTrainPath"; draftTemplateTrainPathId: string }
);

function standarizePath(
  path: TemplateTrainPathSummary | DraftTemplateTrainPathSummary,
): StandardizedPath {
  if ("templateTrainPathId" in path) {
    return {
      key: path.templateTrainPathId,
      name: path.name,
      trainType: path.trainType,
      kind: "templateTrainPath",
      templateTrainPathId: path.templateTrainPathId,
      cachedDurationSec: path.cachedDurationSec,
    };
  } else {
    return {
      key: path.draftTemplateTrainPathId,
      name: path.name,
      trainType: path.trainType,
      kind: "draftTemplateTrainPath",
      draftTemplateTrainPathId: path.draftTemplateTrainPathId,
    };
  }
}

function TemplateTrainPathDrawerContent({
  deleteFn,
  path,
}: {
  deleteFn: () => Promise<void>;
  path: StandardizedPath;
}) {
  const { operationMutation } = useToDoRailway();

  return (
    <div className="flex flex-col gap-8 p-4">
      <div className="flex w-full flex-row items-center gap-4">
        <button
          className="w-1/4 rounded-md bg-sky-600 px-4 py-2 transition-all hover:bg-sky-500 not-disabled:hover:scale-105 active:scale-95 disabled:bg-mist-700 disabled:text-mist-400"
          onClick={() => {
            if (path.kind === "draftTemplateTrainPath") {
              operationMutation.mutate({
                kind: "editDraftTemplateTrainPath",
                draft_id: path.draftTemplateTrainPathId,
              });
            } else {
              operationMutation.mutate({
                kind: "reEditTemplateTrainPath",
                template_id: path.templateTrainPathId,
              });
            }
          }}
        >
          編集
        </button>
      </div>
      <AnimatePresence mode="wait">
        {path.kind === "templateTrainPath" ? (
          <motion.div
            key={path.key}
            initial={{ opacity: 0, y: -10 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 10 }}
          >
            <TemplateTrainPathDetail path={path} />
          </motion.div>
        ) : (
          <motion.div
            key={path.key}
            initial={{ opacity: 0, y: -10 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 10 }}
          >
            <DraftTemplateTrainPathDetail path={path} />
          </motion.div>
        )}
      </AnimatePresence>
      <div className="flex w-full flex-row items-center justify-end gap-4">
        <button
          className="w-1/4 rounded-md bg-red-500/30 px-4 py-2 font-bold text-red-500 transition-all hover:bg-red-500/20 not-disabled:hover:scale-105 active:scale-95 disabled:bg-mist-700 disabled:text-mist-400"
          onClick={async () => {
            await deleteFn();
          }}
        >
          削除
        </button>
      </div>
    </div>
  );
}

function TemplateTrainPathDetail({
  path,
}: {
  path: StandardizedPath & { kind: "templateTrainPath" };
}) {
  const { item } = useTemplateTrainPathView(path.templateTrainPathId);
  if (item === "loading") return <p>Loading...</p>;
  if (item === "error") return <p>Error loading data.</p>;
  const elems = item.timelineElements.map((elem) => ({
    segmentSec: elem.segmentSec,
    bufferSec: elem.bufferSec,
    elemName: elem.name,
  }));

  return (
    <div className="flex w-full flex-col gap-4">
      <ElemList elems={elems} trainType={path.trainType} />
    </div>
  );
}

function DraftTemplateTrainPathDetail({
  path,
}: {
  path: StandardizedPath & { kind: "draftTemplateTrainPath" };
}) {
  const { item } = useDraftTemplateTrainPathView(path.draftTemplateTrainPathId);
  if (item === "loading") return <p>Loading...</p>;
  if (item === "error") return <p>Error loading data.</p>;
  const elems = item.timelineElements.map((elem) => ({
    segmentSec: elem.segmentSec,
    bufferSec: elem.bufferSec,
    elemName: elem.name,
  }));

  return (
    <div className="flex w-full flex-col gap-4">
      <ElemList elems={elems} trainType={path.trainType} />
    </div>
  );
}

type StanderizedPathDetail = {
  trainType: TrainType;
  elems: {
    segmentSec: number;
    bufferSec: number;
    elemName: string;
  }[];
};
function ElemList({ elems, trainType }: StanderizedPathDetail) {
  return (
    <>
      {elems.map((elem, idx) => (
        <div
          key={idx}
          className={`flex w-full flex-row items-center gap-2 rounded-md bg-mist-800 p-2`}
        >
          <div className="flex w-16 flex-col gap-2 text-right text-ellipsis">
            <p className="flex flex-row items-end justify-end gap-1">
              <span className={`line-clamp-1 text-xl font-bold`}>
                {secToMin(elem.segmentSec)}
              </span>
              <span className="text-sm text-mist-400">分</span>
            </p>
            <p className="flex flex-row items-end justify-end gap-1">
              <span className={`line-clamp-1 text-lg font-bold text-mist-400`}>
                {secToMin(elem.bufferSec)}
              </span>
              <span className="text-sm text-mist-400">分</span>
            </p>
          </div>
          <div className="route-line-decoration relative w-5">
            {/* --- 路線図風のライン --- >>>>  */}
            <div
              className={`absolute -top-8 -bottom-8 left-0 z-10 w-5 rounded-t-full rounded-b-full ${deriveTrainTypeColor(trainType)}`}
            />
            <div className="absolute bottom-1 left-0.5 z-20 h-4 w-4 rounded-full border-4 bg-white" />
            {/* --- 路線図風のライン --- <<<<  */}
          </div>
          <div className="w-4/6 text-left">
            <h4 className="line-clamp-1 text-xl font-bold text-ellipsis">
              {elem.elemName}
            </h4>
          </div>
        </div>
      ))}
    </>
  );
}
