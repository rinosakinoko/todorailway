import { AnimatePresence, motion } from "motion/react";
import { RunningView } from "../..";

export function FollowingTimelineElement({
  elems,
}: {
  elems: RunningView["followingTimelineElements"];
}) {
  const perspectiveStyles = ["scale-100", "scale-90", "scale-80"];

  return (
    <div className={`flex w-full items-center`}>
      <AnimatePresence mode="wait">
        <motion.div
          initial={{ opacity: 0, y: -20 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: 20 }}
          key={elems.map((e) => e.id).join("-")}
          className={`flex w-full flex-col-reverse items-center gap-3 pb-3 [@media(min-height:750px)]:gap-12 [@media(min-height:750px)]:pb-12`}
        >
          {elems.slice(0, 2).map((element, index) => (
            <div
              key={element.id}
              className={`w-5/6 rounded-lg bg-mist-800 p-4 font-bold text-white/70 ${perspectiveStyles[index]}`}
            >
              {element.name}
            </div>
          ))}
          {elems.length > 2 && (
            <div
              className={`w-5/6 rounded-lg bg-mist-800 p-4 font-bold text-white/70 ${perspectiveStyles[2]}`}
            />
          )}
        </motion.div>
      </AnimatePresence>
    </div>
  );
}
