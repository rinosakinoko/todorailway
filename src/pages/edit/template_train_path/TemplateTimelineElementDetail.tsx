import { Trash2 } from "lucide-react";
import { minToSec, secToMin } from "../../../utils/time";
import { InlineTextEditor } from "../components";
import { InlineMinutesEditor } from "../components/inlineEditor";
import { AlertIcon } from "../utils/AlertIcon";
import { useTemplateTimelineElement } from "./useTemplateTimelineElement";

export function TemplateTimelineElementDetail({
  elemIdKey,
  closeDrawer,
}: {
  elemIdKey: string;
  closeDrawer: () => void;
}) {
  const { view, mutateTimelineElement, deleteTimelineElement, hasWarning } =
    useTemplateTimelineElement(elemIdKey);

  if (!view) return;
  return (
    <article
      className="flex max-h-full flex-col gap-8 overflow-auto p-4 pb-20"
      key={view.idKey}
    >
      <h4>
        <InlineTextEditor
          className="w-full rounded-md border-none bg-mist-700 p-2 text-2xl font-bold outline-none focus:bg-mist-600"
          value={view.name}
          onConfirm={(name) =>
            mutateTimelineElement({
              kind: "setName",
              name,
            })
          }
        />
      </h4>
      <p className="flex flex-col">
        <label htmlFor="segment-sec-input" className="text-sm">
          集中区間
        </label>
        <span className="flex flex-row items-end gap-2">
          <InlineMinutesEditor
            valueMin={secToMin(view.segmentSec)}
            onConfirm={(newMin) => {
              mutateTimelineElement({
                kind: "segmentDuration",
                duration_sec: minToSec(newMin),
              });
            }}
            className={`rounded-md border-none p-1 text-center text-xl font-bold outline-none focus:bg-mist-600 ${hasWarning("invalidSegmentDuration") ? "bg-red-500/50" : "bg-mist-700"}`}
            id="segment-sec-input"
          />
          <span className="text-sm">分</span>
          {hasWarning("invalidSegmentDuration") && (
            <span className="inline-flex flex-row items-center justify-center gap-2 rounded-md border-3 border-red-500/50 px-2">
              <AlertIcon />
              <span className="font-bold">
                1分以上24時間以内で指定してください
              </span>
            </span>
          )}
        </span>
      </p>
      <p className="flex flex-col">
        <label htmlFor="buffer-sec-input" className="text-sm">
          バッファ区間
        </label>
        <span className="flex flex-row items-end gap-2">
          <InlineMinutesEditor
            valueMin={secToMin(view.bufferSec)}
            onConfirm={(newMin) => {
              mutateTimelineElement({
                kind: "bufferDuration",
                duration_sec: minToSec(newMin),
              });
            }}
            className={`rounded-md border-none p-1 text-center text-xl font-bold outline-none focus:bg-mist-600 ${hasWarning("invalidBufferDuration") ? "bg-red-500/50" : "bg-mist-700"}`}
            id="buffer-sec-input"
          />
          <span className="text-sm">分</span>
          {hasWarning("invalidBufferDuration") && (
            <span className="inline-flex flex-row items-center justify-center gap-2 rounded-md border-3 border-red-500/50 px-2">
              <AlertIcon />
              <span className="font-bold">
                1分以上24時間以内で指定してください
              </span>
            </span>
          )}
        </span>
      </p>

      <div className="flex flex-row justify-end">
        <button
          type="button"
          onClick={async () => {
            await deleteTimelineElement();
            closeDrawer();
          }}
          className="rounded-md bg-red-700/50 p-2 text-red-600 transition-colors hover:bg-red-700/80 active:bg-red-700/90"
        >
          <Trash2 size={16} />
        </button>
      </div>
    </article>
  );
}
