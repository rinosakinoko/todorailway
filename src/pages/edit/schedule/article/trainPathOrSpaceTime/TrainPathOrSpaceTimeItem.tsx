import React, { useCallback } from "react";
import { useScheduleEditInfo } from "../../infoStore";
import GlassCard from "../../../../../components/GlassCard";
import TrainPath from "./TrainPath";
import SpaceTime from "./SpaceTime";
import { AnimatePresence, motion } from "framer-motion";

const TrainPathOrTimeSpace = React.memo(
  ({
    dragHandle,
    isOpen,
    toggleFoldState,
    itemKind,
    idOrIdKey,
  }: {
    itemKind: "trainPath" | "spaceTime";
    idOrIdKey: string;
    dragHandle: React.ReactNode;
    isOpen: boolean;
    toggleFoldState: (pathId: string) => void;
  }) => {
    // 学習メモ：useShallow内部でmap, filterなどの新しい配列が生成される関数の返り値を使用すると、useShallowが無効化される点に注意
    const view = useScheduleEditInfo((s) =>
      s.view.trainPaths.find((p) => {
        if (itemKind === "trainPath")
          return p.kind === "trainPath" && p.view.trainPathId === idOrIdKey;
        if (itemKind === "spaceTime")
          return p.kind === "spaceTime" && p.id_key === idOrIdKey;
      }),
    );

    // viewがなければとりあえず0で処理してフックはすべて呼び出す。そして最後でreturn <></>することで、フックの呼び出し順序が変わらないようにする

    // useMemo/useCallbackで参照固定することで、useEffectの依存関係に入れても無限ループしないようにする

    const togglePathFoldState = useCallback(() => {
      if (!view) return;
      if (view.kind !== "trainPath") return;
      toggleFoldState(view.view.trainPathId);
    }, [toggleFoldState, view]);

    if (!view) {
      return <></>;
    }

    return (
      <AnimatePresence>
        <motion.section
          initial={{ opacity: 0, scale: 0.9 }}
          animate={{ opacity: 1, scale: 1 }}
          exit={{ opacity: 0, scale: 0.9 }}
        >
          <GlassCard className="p-3" radius={15}>
            {itemKind === "trainPath" && (
              <TrainPath
                pathId={idOrIdKey}
                dragHandle={dragHandle}
                isOpen={isOpen}
                toggleFoldState={togglePathFoldState}
              />
            )}
            {itemKind === "spaceTime" && (
              <SpaceTime dragHandle={dragHandle} idKey={idOrIdKey}></SpaceTime>
            )}
          </GlassCard>
        </motion.section>
      </AnimatePresence>
    );
  },
  (prevProps, nextProps) => {
    // dragHandle は毎回参照が変わるので比較から除外する
    return (
      prevProps.itemKind === nextProps.itemKind &&
      prevProps.isOpen === nextProps.isOpen &&
      prevProps.toggleFoldState === nextProps.toggleFoldState
    );
  },
);
export default TrainPathOrTimeSpace;
