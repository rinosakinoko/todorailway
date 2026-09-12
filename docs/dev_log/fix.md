これまでの「ドラッグ操作時」および「データ変更時」に発生していた全件再描画問題の **原因** と **修正（解決策）** をまとめました！📝✨

---

## 📋 問題と修正の全体まとめ

### 1. 親コンポーネント（`TrainPathOrSpaceTimeList`）側の問題

#### ❌ 原因

1. **インラインオブジェクトの動的生成（`React.memo` の破綻）**
   `openFoldState={{ isOpen: ..., toggleFoldState: ... }}` のように、レンダリングのたびに**新しいオブジェクト参照**と**新しい関数**を子要素に渡していました。
   子要素でどれだけ `React.memo` を設定していても、Props の参照が毎回異なるため、比較結果が常に `false` になり全件再描画されていました。
2. **ドラッグ開始時の状態（`isAnyoneDragging`）の連動**
   ドラッグが始まると `isAnyoneDragging` が `true` に切り替わり、全要素の `isOpen` の値が受動的に変わっていたため、ドラッグ開始/終了の瞬間に全要素の `React.memo` が突破されていました。

#### ⭕️ 修正

- 行ごとに中間メモ化コンポーネント（`ListItemWrapper`）を作成し、`useMemo` / `useCallback` で `isOpen` と `toggleFoldState` の参照を**要素単位で完全に固定**しました。

---

### 2. 子コンポーネント（`TrainPathOrTimeSpace`）側の問題

#### ❌ 原因

1. **Selector 内部での配列生成による `useShallow` の無効化**
   Zustand の Selector 内部で `.filter()` や `.flatMap()` を使用して警告データ（`warnings`）を取得していました。
   新しい配列インスタンスが毎回作られてしまうため、`useShallow` を指定していても「新しいオブジェクト」と判断され、ストア更新時に全件再描画が発生していました。
2. **`useScheduleEditInfo` がカスタム比較関数（第二引数 `equalityFn`）非対応**
   ストアフックの仕様上、第二引数で直接比較関数（ディープ比較）を渡すことができませんでした。

#### ⭕️ 修正

1. **生の配列参照の購読 + `useMemo` でのフィルタリング**
   Selector の中では加工せず、ストア内の生の配列（`i.warnings`）をそのまま購読させました。
   コンポーネント内部で `useMemo` を使うことで、`warnings` 配列の参照が変わらない限り Selector 経由の不要な再レンダーを 100% 遮断しました。
2. **`view` と `itemIndex` の検索ロジック統合**
   `findIndex` と `view` の特定を 1 度の `useShallow` にまとめ、自身以外の要素が変更された場合に影響を受けないように最適化しました。

---

## 🛠️ 完成版コード

### 1. `TrainPathOrSpaceTimeList.tsx` (親リスト)

```tsx
import { t } from "i18next";
import React, { useCallback, useMemo } from "react";
import { useShallow } from "zustand/shallow";
import { BetweenHorizonalStart, ClockPlus } from "lucide-react";

import { minToSec } from "../../../../../utils/time";
import {
  SortableItem,
  SortableList,
  WarningMessage,
} from "../../../components";
import {
  DummyDragHandle,
  useLocalizedSort,
} from "../../../components/sortable";
import GlassCard from "../../../../../components/GlassCard";
import WithTip from "../../../../../components/WithTip";

import { useFoldables } from "../../../utils";
import { useScheduleEditInfo } from "../../infoStore";
import TrainPathOrTimeSpace from "./TrainPathOrSpaceTimeItem";

export default function TrainPathOrSpaceTimeList() {
  const {
    sortData: {
      draggingItemSortId,
      isAnyoneDragging,
      sortController,
      sortableLocalItems: itemsWithSortId,
    },
    sortFn,
    foldData: { isOpen, toggleFoldState },
  } = useTrainPathOrSpaceTimeListData();

  const warnings = useScheduleEditInfo(useShallow((i) => i.warnings));

  const dummyOpenFoldState = useMemo(
    () => ({ isOpen: false, toggleFoldState: () => {} }),
    [],
  );

  return (
    <SortableList
      itemsWithSortId={itemsWithSortId}
      sortFn={sortFn}
      draggingOverlayChildren={
        <TrainPathOrTimeSpace
          dragHandle={<DummyDragHandle />}
          frontId={
            itemsWithSortId.find((i) => i.sortId === draggingItemSortId)?.item
              ._frontId || ""
          }
          openFoldState={dummyOpenFoldState}
        />
      }
      sortController={sortController}
    >
      <GlassCard className="flex flex-col gap-2 p-5" radius={20}>
        <WarningMessage
          isVisible={warnings.some((w) => w.kind === "invalidScheduleDuration")}
          message={t("edit.schedule.warning.invalidScheduleDuration")}
        />
        {itemsWithSortId.map(({ item, sortId }) => (
          <ListItemWrapper
            key={sortId}
            sortId={sortId}
            item={item}
            isAnyoneDragging={isAnyoneDragging}
            isOpen={isOpen(item)}
            toggleFoldState={toggleFoldState}
          />
        ))}
        <NewTrainPathButton className={isAnyoneDragging ? "opacity-20" : ""} />
        <WarningMessage
          isVisible={warnings.some((w) => w.kind === "emptySchedule")}
          message={t("edit.schedule.warning.emptySchedule")}
        />
      </GlassCard>
    </SortableList>
  );
}

// ⭕️ 行ごとの要素をメモ化して参照を固定
const ListItemWrapper = React.memo(
  ({
    sortId,
    item,
    isAnyoneDragging,
    isOpen,
    toggleFoldState,
  }: {
    sortId: string;
    item: any;
    isAnyoneDragging: boolean;
    isOpen: boolean;
    toggleFoldState: (item: any) => void;
  }) => {
    const handleToggle = useCallback(() => {
      toggleFoldState(item);
    }, [toggleFoldState, item]);

    const openFoldState = useMemo(
      () => ({
        isOpen: isAnyoneDragging ? false : isOpen,
        toggleFoldState: handleToggle,
      }),
      [isAnyoneDragging, isOpen, handleToggle],
    );

    return (
      <div className="flex flex-col gap-2">
        <SortableItem id={sortId}>
          {(dragHandle) => (
            <TrainPathOrTimeSpace
              frontId={item._frontId}
              dragHandle={dragHandle}
              openFoldState={openFoldState}
            />
          )}
        </SortableItem>
      </div>
    );
  },
);

function useTrainPathOrSpaceTimeListData() {
  const trainPathList = useScheduleEditInfo(
    useShallow((i) => i.view.trainPaths),
  );
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  const foldData = useFoldables(trainPathList, (i) => {
    return i.kind === "trainPath" ? i.view.trainPathId : undefined;
  });

  type SortFn = Parameters<typeof SortableList>[0]["sortFn"];
  const sortFn: SortFn = async ({ from, to }, options) => {
    await mutateSchedule(
      {
        kind: "reorderTrainPath",
        from_index: from,
        to_index: to,
      },
      options,
    );
  };
  const sortData = useLocalizedSort(trainPathList);

  return {
    sortData,
    sortFn,
    foldData,
  };
}

function NewTrainPathButton({
  index,
  className,
}: {
  index?: number;
  className?: string;
}) {
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  const newTrainPath = index
    ? () => mutateSchedule({ kind: "insertTrainPath", index })
    : () => mutateSchedule({ kind: "pushTrainPath" });

  const newSpaceTime = index
    ? () =>
        mutateSchedule({
          kind: "insertSpaceTime",
          duration_sec: minToSec(5),
          index,
        })
    : () =>
        mutateSchedule({
          kind: "pushSpaceTime",
          duration_sec: minToSec(5),
        });

  return (
    <div
      className={`flex flex-row justify-between gap-2 px-30 ${className || ""}`}
    >
      <WithTip description={t("edit.schedule.newTrainPath")}>
        <button onClick={newTrainPath} className="flex flex-row gap-2">
          <BetweenHorizonalStart size={20} />
        </button>
      </WithTip>
      <WithTip description={t("edit.schedule.newSpaceTime")}>
        <button onClick={newSpaceTime} className="flex flex-row gap-2">
          <ClockPlus size={20} />
        </button>
      </WithTip>
    </div>
  );
}
```

---

### 2. `TrainPathOrSpaceTimeItem.tsx` (子アイテム)

```tsx
import React, { useCallback, useMemo } from "react";
import { useShallow } from "zustand/shallow";

import {
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";
import GlassCard from "../../../../../components/GlassCard";
import { useScheduleEditInfo } from "../../infoStore";
import SpaceTime from "./SpaceTime";
import TrainPath from "./TrainPath";
import { TrainPathProvider } from "./TrainPathOrSpaceTimeContext";

// 参照固定用
const EMPTY_WARNINGS: DraftTrainPathWarning[] = [];

interface TrainPathOrTimeSpaceProps {
  frontId: string;
  dragHandle: React.ReactNode;
  openFoldState: {
    isOpen: boolean;
    toggleFoldState: () => void;
  };
}

const TrainPathOrTimeSpace = React.memo(
  ({ frontId, dragHandle, openFoldState }: TrainPathOrTimeSpaceProps) => {
    const mutateSchedule = useScheduleEditInfo((_, m) => m);

    // ⭕️ 1. view と itemIndex を useShallow で一括取得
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

    // ⭕️ 2. 生の warnings 配列参照をそのまま取得（ここで filter/flatMap しない）
    const rawWarnings = useScheduleEditInfo((i) => i.warnings);

    // ⭕️ 3. useMemo を使って自身の警告のみを安全に算出
    const trainPathWarnings = useMemo(() => {
      if (itemIndex < 0) return EMPTY_WARNINGS;

      const matched = rawWarnings
        .filter((w) => w.kind === "trainPath" && w.index === itemIndex)
        .flatMap((w) => w.details);

      return matched.length === 0 ? EMPTY_WARNINGS : matched;
    }, [rawWarnings, itemIndex]);

    const isValidIndex = useCallback(
      (idx: number | undefined): idx is number => {
        return idx !== undefined && idx >= 0;
      },
      [],
    );

    const mutate = useCallback(
      async (command: TrainPathEditCommandForm) => {
        if (!isValidIndex(itemIndex)) return;

        await mutateSchedule({
          kind: "editTrainPath",
          index: itemIndex,
          command,
        });
      },
      [mutateSchedule, itemIndex, isValidIndex],
    );

    const deleteTrainPath = useCallback(() => {
      if (!isValidIndex(itemIndex)) return;
      mutateSchedule({ kind: "removeFromTrainPaths", index: itemIndex });
    }, [mutateSchedule, itemIndex, isValidIndex]);

    if (!view || !isValidIndex(itemIndex)) {
      return null;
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
                isOpen={openFoldState.isOpen}
                toggleFoldState={openFoldState.toggleFoldState}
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
            />
          )}
        </GlassCard>
      </section>
    );
  },
  (prevProps, nextProps) => {
    // ⭕️ 重要な識別子と開閉フラグのみ比較し、ドラッグ用参照更新による再レンダーをガード
    return (
      prevProps.frontId === nextProps.frontId &&
      prevProps.openFoldState.isOpen === nextProps.openFoldState.isOpen
    );
  },
);

export default TrainPathOrTimeSpace;
```
