import { t } from "i18next";
import { Mutator, warningsIncludes } from ".";
import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  TimelineElementEditCommandForm,
} from "../../../bindings/contracts";
import { InlineTextEditor, InlineTimeDeltaEditor } from "../utils";
import { OpenFoldState } from "../utils/sortable";
import Foldable from "../components/foldable";

export default function TimelineElement({
  view,
  mutateTimeElem,
  warnings,
  dragHandle,
  openFoldState,
}: {
  view: DraftTimelineElementView;
  mutateTimeElem: Mutator<TimelineElementEditCommandForm>;
  warnings: DraftTimelineElementWarning[];
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  return (
    <section>
      {" "}
      <Foldable openFoldState={openFoldState}>
        {(btn) => [
          <header>
            {dragHandle}
            <h3>
              {view.name}
              <InlineTextEditor
                defaultValue={view.name || undefined}
                placeholder={t(
                  "edit.schedule.trainPath.timelineElement.namePlaceholder",
                )}
                onConfirm={(name) => {
                  mutateTimeElem({ kind: "setName", name });
                }}
              />
            </h3>
            {btn}
          </header>,
          <article>
            {warningsIncludes(warnings, "notNamed") && (
              <p>
                {t("edit.schedule.trainPath.timelineElement.warning.notNamed")}
              </p>
            )}

            <InlineTextEditor
              defaultValue={view.note || undefined}
              placeholder={""}
              onConfirm={(note) => {
                mutateTimeElem({ kind: "setNote", note });
              }}
            />
            <InlineTimeDeltaEditor
              onConfirm={(sec) => {
                mutateTimeElem({ kind: "segmentDuration", duration_sec: sec });
              }}
              defaultValueSec={view.segmentSec}
            />
            <InlineTimeDeltaEditor
              onConfirm={(sec) => {
                mutateTimeElem({ kind: "bufferDuration", duration_sec: sec });
              }}
              defaultValueSec={view.bufferSec}
            />
          </article>,
        ]}
      </Foldable>
    </section>
  );
}
