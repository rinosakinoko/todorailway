import { t } from "i18next";
import { AvailableCommands, FinishedView } from "..";
import { DispatchMutation } from "../../../backend/useToDoRailway";

export default function Finished({
  mutation,
}: {
  view: FinishedView;
  availableCommands: AvailableCommands;
  mutation: DispatchMutation;
}) {
  return (
    <section className="flex h-screen max-h-screen min-h-screen flex-col items-center justify-center gap-5 p-5">
      <button
        onClick={() => mutation.mutate({ kind: "terminate" })}
        className="rounded-md bg-sky-600/80 px-4 py-2 text-2xl font-bold transition-all hover:scale-105 hover:bg-sky-600 active:scale-95"
      >
        {t("dispatch.exit")}
      </button>
    </section>
  );
}
