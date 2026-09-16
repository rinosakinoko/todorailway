import { AnimatePresence, motion } from "motion/react";
import { RunningView } from "../..";

export function FollowingTimelineElement({
  elems,
}: {
  elems: RunningView["followingTimelineElements"];
}) {
  const elemScaleStyles = ["scale-100", "scale-90", "scale-80"];

  return (
    <div
      className={`flex w-full flex-col-reverse items-center gap-3 pb-3 [@media(min-height:750px)]:gap-12 [@media(min-height:750px)]:pb-12`}
    >
      <AnimatePresence mode="wait">
        {elems.slice(0, 2).map((element, index) => (
          <motion.div
            className={`w-5/6 rounded-lg bg-gray-700 p-4 font-bold text-white/70 ${elemScaleStyles[index]}`}
            initial={{ opacity: 0, y: -20 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 20 }}
            key={element.id}
          >
            {element.name}
          </motion.div>
        ))}
        {elems.length > 2 && (
          <motion.div
            className={`w-5/6 rounded-lg bg-gray-700 p-4 font-bold text-white/70 ${elemScaleStyles[2]}`}
            initial={{ opacity: 0, y: -20 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 20 }}
            key="third-element"
          />
        )}
      </AnimatePresence>
    </div>
  );
}
