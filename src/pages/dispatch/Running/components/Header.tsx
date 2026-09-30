import { t } from "i18next";
import { TrainPathView } from "../../../../bindings/contracts";
import GuardedButton from "../../../../components/GuardedButton";
import {
  adjustedTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../../../utils/trainTypes";
import { DispatchMutation } from "../../../../backend/useToDoRailway";

import { X } from "lucide-react";

export function RunningHeader({
  view,
  mutation,
}: {
  view: TrainPathView;
  mutation: DispatchMutation;
}) {
  return (
    <header className="flex w-full flex-col items-center justify-between gap-2 border-b-2 border-gray-500 bg-gray-700 p-2 text-center text-xl">
      <div className="flex w-full flex-row items-center justify-between gap-4 md:px-10">
        <p
          className={`min-w-25 rounded-sm px-2 py-0.5 font-bold ${deriveTrainTypeColor(view.trainType)}`}
        >
          {adjustedTrainTypeForDisplay(view.trainType)}
        </p>
        <div className="hidden w-8/12 flex-row items-center justify-center gap-2 md:flex">
          <TrainNameH2 name={view.name} />
        </div>
        <GuardedButton
          className={`flex h-10 w-10 items-center justify-center rounded-lg border-2 border-gray-500 text-lg text-gray-400 hover:scale-105 active:scale-90`}
          confirmButtonColor="sky"
          onClick={() => mutation.mutate({ kind: "temporarilyClose" })}
          confirmMessage={t("dispatch.closeConfirm")}
          confirmButtonLabel={t("back")}
          cancelButtonLabel={t("cancel")}
        >
          <X />
        </GuardedButton>
      </div>
      <div className="flex w-full flex-row items-center justify-center md:hidden">
        <TrainNameH2 name={view.name} />
      </div>
    </header>
  );
}

function TrainNameH2({ name }: { name: string }) {
  return (
    <h2 className="w-full rounded-sm bg-gray-600 p-1 text-center font-bold">
      {name}
    </h2>
  );
}
