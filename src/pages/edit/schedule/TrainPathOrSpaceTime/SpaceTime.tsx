import React from "react";
import { TrainPathOrSpaceTimeEditView } from "..";
import { Trash2 } from "lucide-react";
import { useScheduleEditInfo } from "../infoStore";
import { minToSec, secToMin } from "../../../../utils/time";
import { InlineMinutesEditor } from "../../components/inlineEditor";
import { AlertIcon } from "../../utils/AlertIcon";

export const SpaceTime = React.memo(function SpaceTime({
  item,
  dragHandle,
}: {
  item: Extract<TrainPathOrSpaceTimeEditView, { kind: "spaceTime" }>;
  dragHandle: React.ReactNode;
}) {
  const mutation = useScheduleEditInfo((_, m) => m);
  const warnings = useScheduleEditInfo((s) => s.warnings);
  return (
    <div className="flex flex-row items-center justify-between gap-4 overflow-hidden rounded-md bg-mist-800 p-2 pr-4 transition-colors">
      <div className="flex flex-row items-center justify-start gap-4">
        <div>{dragHandle}</div>
        <p className="flex flex-row items-center gap-2">
          <InlineMinutesEditor
            valueMin={secToMin(item.duration_sec)}
            onConfirm={(newMin) => {
              mutation({
                kind: "setSpaceTimeDuration",
                id_key: item.id_key,
                duration_sec: minToSec(newMin),
              });
            }}
            className="rounded-md border-none bg-mist-700 p-1 text-center text-xl font-bold outline-none focus:bg-mist-600"
            id="segment-sec-input"
          />
          <span className="text-sm text-mist-400">分</span>
          {warnings.some((w) => w.kind === "invalidSpaceTime") ? (
            <span className="inline-flex flex-row items-center justify-center gap-2 rounded-md border-3 border-red-500/50 px-2">
              <AlertIcon />
              <span className="text-sm">
                1分以上24時間以内で指定してください
              </span>
            </span>
          ) : (
            <span className="text-mist-400">（乗り換え時間）</span>
          )}
        </p>
      </div>
      <div>
        <button
          onClick={() =>
            mutation({ kind: "removeSpaceTime", id_key: item.id_key })
          }
          className="rounded-md bg-red-700/50 p-2 text-red-600 transition-colors hover:bg-red-700/80 active:bg-red-700/90"
        >
          <Trash2 size={16} />
        </button>
      </div>
    </div>
  );
});
