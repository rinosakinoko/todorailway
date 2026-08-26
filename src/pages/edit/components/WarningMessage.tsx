import { TriangleAlert } from "lucide-react";
import { AnimatePresence, motion } from "framer-motion";

export default function WarningMessage({
  message,
  isVisible,
}: {
  isVisible: boolean;
  message: string;
}) {
  return (
    <AnimatePresence>
      {isVisible && (
        <motion.div
          className="pt-1"
          initial={{ opacity: 0, x: -10 }}
          animate={{ opacity: 1, x: 0 }}
          exit={{ opacity: 0, x: 10 }}
        >
          <div
            className={
              "flex flex-row items-center justify-start gap-1 rounded-xl px-5"
            }
          >
            <TriangleAlert size={18} className="text-red-700" />
            <span className="text-red-700">{message}</span>
          </div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
