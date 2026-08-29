import {
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";

import React, { useCallback } from "react";
import { useScheduleEditInfo } from "../../infoStore";
import { TrainPathProvider } from "./TrainPathOrSpaceTimeContext";
import GlassCard from "../../../../../components/GlassCard";
import TrainPath from "./TrainPath";
import SpaceTime from "./SpaceTime";
import { useShallow } from "zustand/shallow";

// 参照固定用
const EMPTY_WARNINGS: DraftTrainPathWarning[] = [];

const TrainPathOrTimeSpace = React.memo(
  ({
    frontId,
    dragHandle,
    isOpen,
    toggleFoldState,
  }: {
    frontId: string;
    dragHandle: React.ReactNode;
    isOpen: boolean;
    toggleFoldState: (pathId: string) => void;
  }) => {
    const mutateSchedule = useScheduleEditInfo((_, m) => m);

    // 学習メモ：useShallow内部でmap, filterなどの新しい配列が生成される関数の返り値を使用すると、useShallowが無効化される点に注意
    const { view, itemIndex } = useScheduleEditInfo(
      useShallow((s) => {
        const index = s.view.trainPaths.findIndex(
          (p) => p._frontId === frontId,
        );
        return {
          view: index >= 0 ? s.view.trainPaths[index] : undefined,
          itemIndex: index,
        };
      }),
    );

    // viewがなければとりあえず0で処理してフックはすべて呼び出す。そして最後でreturn <></>することで、フックの呼び出し順序が変わらないようにする

    const trainPathWarnings = useScheduleEditInfo(
      useShallow((i) => {
        if (itemIndex < 0) return EMPTY_WARNINGS;

        const matched = i.warnings
          .filter((w) => w.kind === "trainPath")
          .filter((w) => w.index === itemIndex)
          .flatMap((w) => w.details);

        return matched.length > 0 ? matched : EMPTY_WARNINGS;
      }),
    );

    const isValidIndex = useCallback(
      (idx: number | undefined): idx is number => {
        // 型では 負の数 かどうかは表現できないけどしゃぁない
        return idx !== undefined && idx >= 0;
      },
      [itemIndex],
    );

    // useMemo/useCallbackで参照固定することで、useEffectの依存関係に入れても無限ループしないようにする
    const mutate = useCallback(
      async (command: TrainPathEditCommandForm) => {
        if (!isValidIndex(itemIndex)) return;

        await mutateSchedule({
          kind: "editTrainPath",
          index: itemIndex,
          command,
        });
      },
      [mutateSchedule, itemIndex],
    );

    const deleteTrainPath = useCallback(() => {
      if (!isValidIndex(itemIndex)) return;
      mutateSchedule({ kind: "removeFromTrainPaths", index: itemIndex });
    }, [mutateSchedule, itemIndex]);

    const togglePathFoldState = useCallback(() => {
      if (!view) return;
      if (view.kind !== "trainPath") return;
      toggleFoldState(view.view.trainPathId);
    }, [toggleFoldState, view]);

    if (!view || !isValidIndex(itemIndex)) {
      return <></>;
    }
    console.log(`${view.kind}-${itemIndex} render`);
    return (
      <section>
        <GlassCard className="p-3" radius={15}>
          {view.kind === "trainPath" && (
            <TrainPathProvider
              view={view.view}
              warnings={trainPathWarnings}
              mutateTrainPath={mutate}
              deleteTrainPath={deleteTrainPath}
            >
              <TrainPath
                dragHandle={dragHandle}
                isOpen={isOpen}
                toggleFoldState={togglePathFoldState}
              />
            </TrainPathProvider>
          )}
          {view.kind === "spaceTime" && (
            <SpaceTime
              view={view}
              mutateTrainPath={mutate}
              deleteTrainPath={deleteTrainPath}
              dragHandle={dragHandle}
              itemIndex={itemIndex}
            ></SpaceTime>
          )}
        </GlassCard>
      </section>
    );
  },
  (prevProps, nextProps) => {
    // dragHandle は毎回参照が変わるので比較から除外する
    return (
      prevProps.frontId === nextProps.frontId &&
      prevProps.isOpen === nextProps.isOpen &&
      prevProps.toggleFoldState === nextProps.toggleFoldState
    );
  },
);
export default TrainPathOrTimeSpace;
