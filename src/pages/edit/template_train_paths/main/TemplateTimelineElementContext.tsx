import React, { createContext, useContext, useMemo } from "react";
import {
  DraftTemplateTimelineElementView,
  DraftTemplateTimelineElementWarning,
  TemplateTimelineElementEditCommandForm,
} from "../../../../bindings/contracts";
import { Mutator } from "..";

type TemplateTimelineElementContextValue = {
  view: DraftTemplateTimelineElementView;
  warnings: DraftTemplateTimelineElementWarning[];
  mutateTimeElem: Mutator<TemplateTimelineElementEditCommandForm>;
  deleteTimeElem: () => void;
};

const TemplateTimelineElementContext =
  createContext<TemplateTimelineElementContextValue | null>(null);

export function TemplateTimelineElementProvider({
  view,
  warnings,
  mutateTimeElem,
  deleteTimeElem,
  children,
}: React.PropsWithChildren<TemplateTimelineElementContextValue>) {
  const value = useMemo(
    () => ({ view, warnings, mutateTimeElem, deleteTimeElem }),
    [view, warnings, mutateTimeElem, deleteTimeElem],
  );
  return (
    <TemplateTimelineElementContext.Provider value={value}>
      {children}
    </TemplateTimelineElementContext.Provider>
  );
}

export function useTemplateTimelineElement() {
  const ctx = useContext(TemplateTimelineElementContext);
  if (!ctx) {
    throw new Error(
      "useTemplateTimelineElement must be used within TemplateTimelineElementProvider",
    );
  }
  return ctx;
}

export function useTemplateTimelineElementActions() {
  const { mutateTimeElem, deleteTimeElem } = useTemplateTimelineElement();
  return useMemo(
    () => ({
      setName: (name: string) => mutateTimeElem({ kind: "setName", name }),
      setNote: (note: string) => mutateTimeElem({ kind: "setNote", note }),
      setSegmentDuration: (sec: number) =>
        mutateTimeElem({ kind: "segmentDuration", duration_sec: sec }),
      setBufferDuration: (sec: number) =>
        mutateTimeElem({ kind: "bufferDuration", duration_sec: sec }),
      delete: deleteTimeElem,
    }),
    [mutateTimeElem, deleteTimeElem],
  );
}
