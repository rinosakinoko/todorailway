import React from "react";
import { TrainPathOrSpaceTimeEditView } from "../..";
import { Trash2 } from "lucide-react";
import { useScheduleEditInfo } from "../../infoStore";
import { secToMin } from "../../../../../utils/time";

export const SpaceTime = React.memo(
  ({
    item,
    dragHandle,
  }: {
    item: Extract<TrainPathOrSpaceTimeEditView, { kind: "spaceTime" }>;
    dragHandle: React.ReactNode;
  }) => {
    const mutation = useScheduleEditInfo((_, m) => m);
    return (
      <div className="flex flex-row items-center justify-between gap-4 overflow-hidden rounded-md bg-mist-800 p-2 pr-4 transition-colors">
        <div className="flex flex-row items-center justify-start gap-4">
          <div>{dragHandle}</div>
          <div>{secToMin(item.duration_sec)}</div>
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
  },
);
