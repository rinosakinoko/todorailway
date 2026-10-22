import React from "react";
import { TrainPathOrSpaceTimeEditView } from "../..";
import { Trash2 } from "lucide-react";
import { useScheduleEditInfo } from "../../infoStore";
import { minToSec, secToMin } from "../../../../../utils/time";
import { InlineMinutesEditor } from "../../../components/inlineEditor";

export const SpaceTime = React.memo(function SpaceTime({
  item,
  dragHandle,
}: {
  item: Extract<TrainPathOrSpaceTimeEditView, { kind: "spaceTime" }>;
  dragHandle: React.ReactNode;
}) {
  const mutation = useScheduleEditInfo((_, m) => m);
  return (
    <div className="flex flex-row items-center justify-between gap-4 overflow-hidden rounded-md bg-mist-800 p-2 pr-4 transition-colors">
      <div className="flex flex-row items-center justify-start gap-4">
        <div>{dragHandle}</div>
        <p className="flex flex-row items-end gap-2">
          <span className="text-mist-400">乗り換え時間</span>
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
