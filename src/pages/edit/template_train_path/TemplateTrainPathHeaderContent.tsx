import { InlineTextEditor } from "../components";

import React from "react";

import { useTemplateTrainPathEditInfo } from "./infoStore";
import { EditMutation } from "../../../backend/useToDoRailway";
import {
  deriveTrainTypeColor,
  TrainTypeSelect,
} from "../../../utils/trainTypes";

export const TemplateTrainPathHeaderContent = React.memo(
  function TemplateTrainPathHeaderContent({
    mutation,
  }: {
    mutation: EditMutation;
  }) {
    const view = useTemplateTrainPathEditInfo((i) => i.view);
    const warnings = useTemplateTrainPathEditInfo((i) => i.warnings);
    const mutatePath = useTemplateTrainPathEditInfo((_, m) => m);
    return (
      <div className="flex h-full flex-col justify-between overflow-auto bg-mist-800 px-4 py-8">
        <div className="flex flex-col gap-4">
          <div className="flex flex-col">
            <label htmlFor="train-type-select" className="text-sm">
              種別
            </label>
            <h1>
              <TrainTypeSelect
                id="train-type-select"
                exclude={["extra"]}
                className={`w-20 rounded-sm border-none px-2 py-1 font-bold outline-none ${deriveTrainTypeColor(view.trainType)} `}
                value={view.trainType}
                onChange={(trainType) =>
                  mutatePath({ kind: "setTrainType", train_type: trainType })
                }
              />
            </h1>
          </div>
          <div className="flex flex-col">
            <label htmlFor="train-path-input" className="text-sm">
              名前
            </label>
            <h1>
              <InlineTextEditor
                id="train-path-input"
                value={view.name}
                onConfirm={(name) => mutatePath({ kind: "setName", name })}
                className={`w-full rounded-md border-none bg-mist-700 p-2 outline-none focus:bg-mist-600`}
              />
            </h1>
          </div>
        </div>
        <div className="flex flex-row justify-between">
          <button
            className="rounded-md bg-sky-600 px-4 py-2 transition-all hover:bg-sky-500 not-disabled:hover:scale-105 active:scale-95 disabled:bg-mist-700 disabled:text-mist-400"
            onClick={async () => await mutation.mutateAsync({ kind: "close" })}
          >
            保存して中断
          </button>
          <button
            disabled={!(warnings.length === 0)}
            className={`rounded-md bg-sky-600 px-4 py-2 transition-all hover:bg-sky-500 not-disabled:hover:scale-105 active:scale-95 disabled:bg-mist-700 disabled:text-mist-400 ${warnings.length === 0 ? "animate-pulse" : ""}`}
            onClick={async () => {
              try {
                await mutation.mutateAsync({ kind: "finalize" });
              } catch (e) {
                console.error("Error finalizing edit", e);
              }
            }}
          >
            確定保存
          </button>
        </div>
      </div>
    );
  },
);
