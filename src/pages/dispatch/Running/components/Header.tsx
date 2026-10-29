import { t } from "i18next";
import {
  TrainPathDispatchView,
  UtcString,
} from "../../../../bindings/contracts";
import GuardedButton from "../../../../components/GuardedButton";
import {
  adjustedTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../../../utils/trainTypes";
import { DispatchMutation } from "../../../../backend/useToDoRailway";

import { X } from "lucide-react";
import {
  splitLocalDateTime,
  toLocalDateTimeString,
  useNow,
} from "../../../../utils/time";

export function RunningHeader({
  view,
  mutation,
}: {
  view: TrainPathDispatchView;
  mutation: DispatchMutation;
}) {
  return (
    <header className="b flex w-full flex-col items-center justify-between gap-2 bg-mist-800 p-2 text-center text-xl">
      <div className="flex w-full flex-row items-center justify-between gap-4 py-2 md:px-4">
        <div className="flex w-full flex-row items-center justify-start gap-4">
          <p
            className={`min-w-25 rounded-sm px-4 py-1 text-2xl font-bold ${deriveTrainTypeColor(view.trainType)}`}
          >
            {adjustedTrainTypeForDisplay(view.trainType)}
          </p>
          <div className="hidden w-8/12 flex-row justify-start gap-2 md:flex">
            <TrainNameH2 name={view.name} />
          </div>
        </div>
        <div className="flex w-full flex-row items-center justify-end gap-4">
          <NowTimeDisplay />
          <GuardedButton
            className={`flex h-10 w-10 items-center justify-center rounded-lg text-lg text-mist-400 transition-colors hover:scale-105 hover:bg-mist-700 active:scale-90`}
            confirmButtonColor="sky"
            onClick={() => mutation.mutate({ kind: "temporarilyClose" })}
            confirmMessage={t("dispatch.closeConfirm")}
            confirmButtonLabel={t("back")}
            cancelButtonLabel={t("cancel")}
          >
            <X />
          </GuardedButton>
        </div>
      </div>
      <div className="flex w-full flex-row items-center justify-center md:hidden">
        <TrainNameH2 name={view.name} />
      </div>
    </header>
  );
}
function NowTimeDisplay() {
  const now = useNow();
  return (
    <p className="text-2xl font-bold">
      {
        splitLocalDateTime(
          toLocalDateTimeString(now.toString() as UtcString),
        )[1]
      }
    </p>
  );
}

function TrainNameH2({ name }: { name: string }) {
  return (
    <h2 className="w-fullp-1 line-clamp-1 p-1 text-left text-2xl font-bold text-ellipsis whitespace-normal">
      {name}
    </h2>
  );
}
