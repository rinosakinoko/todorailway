import { TextInputWithAction } from "../../components/inlineEditor";
import {
  deriveTrainTypeColor,
  TrainTypeSelect,
} from "../../../../utils/trainTypes";
import { ClockPlus, Plus, TextSearch } from "lucide-react";
import { hourToMin, minToSec, secToMin } from "../../../../utils/time";
import { TemplateTrainPathReference } from "./TemplateTrainPathReference";
import { useState } from "react";
import { TrainType } from "../../../../bindings/type";
import { Mutator } from "..";
import { ScheduleEditCommandForm } from "../../../../bindings/contracts";
import { useScheduleEditInfo } from "../infoStore";

export function NewItemButtons({
  mutateSchedule,
}: {
  mutateSchedule: Mutator<ScheduleEditCommandForm>;
}) {
  return (
    <div className="flex flex-col gap-4 px-4 py-8">
      <NewTrainPathButton mutateSchedule={mutateSchedule} />
      <NewTemplateTrainPathButton />
      <NewSpaceTimeButton mutateSchedule={mutateSchedule} />
    </div>
  );
}

function NewTrainPathButton({
  mutateSchedule,
}: {
  mutateSchedule: Mutator<ScheduleEditCommandForm>;
}) {
  const w = useScheduleEditInfo((i) => i.warnings);
  const [newTrainType, setNewTrainType] = useState<TrainType>("local");

  const isEmptySchedule = w.map((w) => w.kind).includes("emptySchedule");
  return (
    <div
      className={`${isEmptySchedule ? "animate-border-glow" : ""} relative flex flex-row items-center gap-2 rounded-md bg-mist-800 p-2`}
    >
      <Plus />
      <TrainTypeSelect
        className={`${deriveTrainTypeColor(newTrainType)} w-20 rounded-sm px-2 py-0.5 font-bold`}
        exclude={["extra"]}
        value={newTrainType}
        onChange={setNewTrainType}
      />
      <TextInputWithAction
        placeholder="トレパス名を入力して新規追加"
        onConfirm={(name) =>
          mutateSchedule({
            kind: "pushTrainPath",
            name,
            train_type: newTrainType,
          })
        }
      />
    </div>
  );
}

function NewTemplateTrainPathButton() {
  const [isTemplateRefOpen, setIsTemplateRefOpen] = useState(false);
  const w = useScheduleEditInfo((i) => i.warnings);
  const isEmptySchedule = w.map((w) => w.kind).includes("emptySchedule");
  return (
    <div
      className={`${isEmptySchedule ? "animate-border-glow" : ""} flex flex-row items-center justify-between gap-2 rounded-md bg-mist-800 px-4 py-2`}
    >
      <div className="flex flex-row items-center gap-2">
        <p>トレパステンプレートから追加</p>
      </div>
      <button
        type="button"
        onClick={() => setIsTemplateRefOpen(true)}
        className="flex flex-row items-center gap-2 rounded-md bg-sky-600 px-4 py-1 transition-transform hover:scale-110 active:scale-95"
      >
        <span>参照</span>
        <TextSearch size={20} />
      </button>
      <TemplateTrainPathReference
        isOpen={isTemplateRefOpen}
        setIsOpen={setIsTemplateRefOpen}
      />
    </div>
  );
}

function NewSpaceTimeButton({
  mutateSchedule,
}: {
  mutateSchedule: Mutator<ScheduleEditCommandForm>;
}) {
  const [newSpaceTimeDurationSec, setNewSpaceTimeDurationSec] =
    useState<number>(minToSec(30));
  return (
    <div className="flex flex-row items-center justify-between gap-2 rounded-md bg-mist-800 px-4 py-2">
      <div className="flex flex-row items-center gap-2">
        <label htmlFor="new-space-time-input">乗り換え時間</label>
        <input
          id="new-space-time-input"
          className="rounded-md bg-mist-700 text-center text-xl font-bold"
          type="number"
          max={hourToMin(24)}
          min={1}
          value={secToMin(newSpaceTimeDurationSec)}
          onChange={(e) => {
            const min = Number(e.target.value);
            if (1 <= min && min <= hourToMin(24)) {
              setNewSpaceTimeDurationSec(minToSec(min));
            }
          }}
        />
        <label htmlFor="new-space-time-input">分</label>
      </div>
      <button
        type="button"
        onClick={() => {
          mutateSchedule({
            kind: "pushSpaceTime",
            duration_sec: newSpaceTimeDurationSec,
          });
        }}
        className="flex flex-row items-center gap-2 rounded-md bg-sky-600 px-4 py-1 transition-transform hover:scale-110 active:scale-95"
      >
        <span>追加</span>
        <ClockPlus size={20} />
      </button>
    </div>
  );
}
