import { t } from "i18next";
import { Mutatior, TrainPathOrSpaceTimeEditView, warningsIncludes } from ".";
import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  DraftTrainPathWarning,
  TimelineElementEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../bindings/contracts";

import {
  convertTrainTypeForDisplay,
  TrainTypeSelect,
} from "../../../utils/trainTypes";
import { DurationInput, secToHourMin, secToMin } from "../../../utils/time";
import { SortableList } from "../utils";

export default function TrainPathOrTimeSpace({
  view,
  mutateTrainPath,
  warnings,
}: {
  view: TrainPathOrSpaceTimeEditView;
  mutateTrainPath: Mutatior<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
}) {
  return (
    <>
      <div>
        {view.kind === "trainPath" && (
          <TrainPath
            view={view.view}
            mutateTrainPath={mutateTrainPath}
            warnings={warnings}
          ></TrainPath>
        )}
        {view.kind === "spaceTime" && (
          <SpaceTime
            duration_sec={view.duration_sec}
            mutateTrainPath={mutateTrainPath}
          ></SpaceTime>
        )}
      </div>
    </>
  );
}
type TrainPathEditView = Extract<
  TrainPathOrSpaceTimeEditView,
  { kind: "trainPath" }
>["view"];

function TrainPath({
  view,
  mutateTrainPath,
  warnings,
}: {
  view: TrainPathEditView;
  mutateTrainPath: Mutatior<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
}) {
  return (
    <>
      <h2>{view.name}</h2>
      {warningsIncludes(warnings, "notNamed") && (
        <p>{t("edit.schedule.trainPath.warning.notNamed")}</p>
      )}
      <input
        type="text"
        onBlur={(e) => {
          mutateTrainPath({ kind: "setName", name: e.currentTarget.value });
        }}
      />
      <p>{view.trainType ? convertTrainTypeForDisplay(view.trainType) : ""}</p>
      {warningsIncludes(warnings, "withoutTrainType") && (
        <p>{t("edit.schedule.trainPath.warning.withoutTrainType")}</p>
      )}
      <TrainTypeSelect
        exclude={["extra"]}
        onChange={(t) => {
          mutateTrainPath({ kind: "setTrainType", train_type: t });
        }}
        defaultValue={view.trainType ? view.trainType : undefined}
      />

      <SortableList
        items={view.timelineElements}
        sortFn={async ({ from, to }) => {
          await mutateTrainPath({
            kind: "reorderTimelineElement",
            from_index: from,
            to_index: to,
          });
        }}
        buttons={{
          pushNewItemButton() {
            return (
              <button
                onClick={() => {
                  mutateTrainPath({ kind: "pushTimelineElement" });
                }}
              >
                {t("edit.schedule.trainPath.newTimelineElement")}
              </button>
            );
          },
        }}
      >
        {({ index, item }) => {
          const mutateTimelineElement: Mutatior<
            TimelineElementEditCommandForm
          > = async (command: TimelineElementEditCommandForm) => {
            await mutateTrainPath({
              kind: "editTimelineElement",
              index,
              command,
            });
          };
          return {
            sortableItem: (
              <>
                <TimelineElement
                  view={item}
                  mutateTimeElem={mutateTimelineElement}
                  warnings={extractTrainPathsWarnings(index, warnings)}
                />
                <button
                  onClick={() => {
                    mutateTrainPath({ kind: "removeTimelineElement", index });
                  }}
                >
                  {t("edit.schedule.trainPath.delete")}
                </button>
              </>
            ),
            header: (
              <>
                <span>{item.name}</span>
              </>
            ),
            insertButton: (
              <>
                <button
                  onClick={() => {
                    mutateTrainPath({ kind: "insertTimelineElement", index });
                  }}
                >
                  {t("edit.schedule.trainPath.newTimelineElement")}
                </button>
              </>
            ),
          };
        }}
      </SortableList>
    </>
  );
}

function extractTrainPathsWarnings(
  index: number,
  warnings: DraftTrainPathWarning[],
): DraftTimelineElementWarning[] {
  return warnings
    .filter((w) => w.kind === "timelineElement")
    .filter((w) => w.index === index)
    .flatMap((w) => w.details);
}
function TimelineElement({
  view,
  mutateTimeElem,
  warnings,
}: {
  view: DraftTimelineElementView;
  mutateTimeElem: Mutatior<TimelineElementEditCommandForm>;
  warnings: DraftTimelineElementWarning[];
}) {
  return (
    <>
      <h3>{view.name}</h3>
      {warningsIncludes(warnings, "notNamed") && (
        <p>{t("edit.schedule.trainPath.timelineElement.warning.notNamed")}</p>
      )}
      <input
        type="text"
        onBlur={(e) => {
          mutateTimeElem({ kind: "setName", name: e.currentTarget.value });
        }}
      />
      <input
        type="text"
        onBlur={(e) => {
          mutateTimeElem({ kind: "setNote", note: e.currentTarget.value });
        }}
      />
      <p>
        {secToMin(view.segmentSec)}
        {t("minutes")}
      </p>
      <DurationInput
        defaultValueSec={view.segmentSec}
        blurHandler={(totalSeconds) => {
          mutateTimeElem({
            kind: "segmentDuration",
            duration_sec: totalSeconds,
          });
        }}
      />
      <p>
        {secToMin(view.bufferSec)}
        {t("minutes")}
      </p>
      <DurationInput
        defaultValueSec={view.bufferSec}
        blurHandler={(totalSeconds) => {
          mutateTimeElem({
            kind: "bufferDuration",
            duration_sec: totalSeconds,
          });
        }}
      />
    </>
  );
}

function SpaceTime({
  duration_sec,
  mutateTrainPath,
}: {
  duration_sec: number;
  mutateTrainPath: Mutatior<TrainPathEditCommandForm>;
}) {
  return (
    <>
      <h2>
        {secToHourMin(duration_sec).hour} {t("hours")}
        {secToHourMin(duration_sec).min} {t("minutes")}
      </h2>
      <DurationInput
        defaultValueSec={duration_sec}
        blurHandler={(totalSeconds) => {
          mutateTrainPath({
            kind: "setSpaceTime",
            duration_sec: totalSeconds,
          });
        }}
      />
    </>
  );
}
