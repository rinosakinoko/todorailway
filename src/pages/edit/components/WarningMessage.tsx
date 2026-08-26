import { TriangleAlert } from "lucide-react";
import { AnimatePresence, motion } from "framer-motion";

export default function WarningMessage({
  messages,
  isVisible,
}: {
  isVisible: boolean;
  messages: string[];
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
              "flex flex-row items-center justify-start gap-3 rounded-xl bg-red-200/50 px-5 py-1"
            }
          >
            <TriangleAlert size={20} className="text-red-700" />
            <ul>
              {messages.map((message, index) => (
                <li>
                  <p key={index} className="text-red-700">
                    {message}
                  </p>
                </li>
              ))}
            </ul>
          </div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
