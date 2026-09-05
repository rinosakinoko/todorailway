import { TemplateTimelineElementProvider } from "./TemplateTimelineElementContext";

import { useCallback, useMemo } from "react";

import { AnimatePresence, motion } from "framer-motion";
import { TemplateTimelineElementHeader } from "./TemplateTimelineElementHeader";
import { TemplateTimelineElementArticle } from "./TemplateTimelineElementArticle";
import { useTemplateTrainPathEditInfo } from "../infoStore";
import { Mutator } from "..";
import { TemplateTimelineElementEditCommandForm } from "../../../../bindings/contracts";

export function TemplateTimelineElement({
  elemIdKey,
  dragHandle,
  isFirst,
}: {
  elemIdKey: string;

  dragHandle: React.ReactNode;
  isFirst?: boolean;
}) {
  const view = useTemplateTrainPathEditInfo((s) =>
    s.view.timelineElements.find((el) => el.idKey === elemIdKey),
  );
  const mutateTrainPath = useTemplateTrainPathEditInfo((_, m) => m);
  const mutateTimeElem: Mutator<TemplateTimelineElementEditCommandForm> =
    useCallback(async (cmd: TemplateTimelineElementEditCommandForm) => {
      await mutateTrainPath({
        kind: "editTimelineElement",
        id_key: elemIdKey,
        command: cmd,
      });
    }, []);
  const deleteTimeElem = useCallback(async () => {
    await mutateTrainPath({
      kind: "removeTimelineElement",
      id_key: elemIdKey,
    });
  }, []);

  const pathWarnings = useTemplateTrainPathEditInfo((s) => s.warnings);
  const warnings = useMemo(() => {
    return pathWarnings
      .filter(
        (w): w is typeof w & { kind: "timelineElement" } =>
          w.kind === "timelineElement" && w.id_key === elemIdKey,
      )
      .flatMap((w) => w.details);
  }, [pathWarnings, elemIdKey]);

  if (!view) return <></>;

  return (
    <AnimatePresence>
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        exit={{ opacity: 0, y: -20 }}
      >
        <TemplateTimelineElementProvider
          view={view}
          warnings={warnings}
          mutateTimeElem={mutateTimeElem}
          deleteTimeElem={deleteTimeElem}
        >
          <section className="relative">
            {/* --- ドラッグハンドル --- */}
            <div className="absolute z-30 flex h-full flex-col items-center justify-center pl-1">
              {dragHandle}
            </div>
            {/* --- 路線図風のライン --- */}
            <div
              className={`absolute -bottom-8 left-10 z-10 w-5 rounded-b-full bg-cyan-400 ${isFirst ? "top-4 rounded-t-full" : "-top-2 rounded-t-full"}`}
            />
            <div className="absolute bottom-5.5 left-10 z-20 h-5 w-5 rounded-full border-4 border-cyan-400 bg-white" />
            {/* --- ここから下は、TimelineElementの中身 --- */}
            <div className="relative z-0 flex w-full flex-col gap-3 rounded-lg bg-white/60 p-5 pl-20">
              <TemplateTimelineElementHeader />
              <TemplateTimelineElementArticle />
            </div>
          </section>
        </TemplateTimelineElementProvider>
      </motion.div>
    </AnimatePresence>
  );
}
