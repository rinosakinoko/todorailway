import { MutationCustomizeOptions } from "../../schedule";
import { DragDropProvider } from "@dnd-kit/react";
import { isSortable } from "@dnd-kit/react/sortable";
import { useEffect, useState } from "react";

export function SortableList({
  children,

  sortFn,
}: {
  children: React.ReactNode;

  sortFn: (
    { from, to }: { from: number; to: number },
    options: MutationCustomizeOptions,
  ) => Promise<void>;
}) {
  // ブリュートフォースリセットは本来あまり好ましくないが、dnd-kitのSortableContextの内部状態をリセットするためには、強制再レンダリングを起こさせるしか無い。中身がブラックボックスだからね...。あとエラー時のみなので、UX的には許容範囲だと思う。
  const [resetKey, setResetKey] = useState(0);
  const [bgStyle, setBgStyle] = useState<"" | "bg-red-500/40">("");

  useEffect(() => {
    // setTimeoutはコンポーネントのライフサイクルと同期しないので、useEffectで管理する！
    if (bgStyle === "") return;
    const timer = setTimeout(() => {
      setBgStyle("");
    }, 500);
    return () => clearTimeout(timer);
  }, [bgStyle]);

  const rollback = () => {
    setResetKey((k) => k + 1);
    setBgStyle("bg-red-500/40");
  };
  return (
    <div key={resetKey} className={`transition-colors duration-300 ${bgStyle}`}>
      <DragDropProvider
        onDragStart={() => {}}
        onDragEnd={(event) => {
          if (event.canceled) return;

          const { source } = event.operation;
          if (isSortable(source)) {
            const { initialIndex, index } = source;
            if (initialIndex !== index) {
              sortFn({ from: initialIndex, to: index }, undefined).catch(() => {
                rollback();
              });
            }
          }
        }}
      >
        {children}
      </DragDropProvider>
    </div>
  );
}
