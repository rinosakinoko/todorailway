import React, { createContext, useContext, useMemo } from "react";
import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  TimelineElementEditCommandForm,
} from "../../../../../../../../../bindings/contracts";
import { Mutator } from "../../../../../..";

type TimelineElementContextValue = {
  view: DraftTimelineElementView;
  warnings: DraftTimelineElementWarning[];
  mutateTimeElem: Mutator<TimelineElementEditCommandForm>;
  deleteTimeElem: () => void;
};

const TimelineElementContext =
  createContext<TimelineElementContextValue | null>(null);

export function TimelineElementProvider({
  view,
  warnings,
  mutateTimeElem,
  deleteTimeElem,
  children,
}: React.PropsWithChildren<TimelineElementContextValue>) {
  const value = useMemo(
    () => ({ view, warnings, mutateTimeElem, deleteTimeElem }),
    [view, warnings, mutateTimeElem, deleteTimeElem],
  );
  return (
    <TimelineElementContext.Provider value={value}>
      {children}
    </TimelineElementContext.Provider>
  );
}

export function useTimelineElement() {
  const ctx = useContext(TimelineElementContext);
  if (!ctx) {
    throw new Error(
      "useTimelineElement must be used within TimelineElementProvider",
    );
  }
  return ctx;
}

export function useTimelineElementActions() {
  const { mutateTimeElem, deleteTimeElem } = useTimelineElement();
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
