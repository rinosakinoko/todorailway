import { ChevronLeft } from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { useEffect, useState } from "react";

export type DrawerControls = {
  openDrawer: (id: string, content: React.ReactNode) => void;
  closeDrawer: () => void;
  isOpen: boolean;
  id: string | null;
};

export function PageWithDrawer({
  children,
}: {
  children: (controls: DrawerControls) => React.ReactNode;
}) {
  const [drawerContent, setDrawerContent] = useState<React.ReactNode>(null);
  const [isOpen, setIsOpen] = useState(false);
  const [id, setId] = useState<string | null>(null);

  const pageAnimationProps = {
    initial: { x: -40, opacity: 0 },
    animate: { x: 0, opacity: 1 },
    exit: { x: -40, opacity: 0 },
    transition: { duration: 0.2 },
  };
  return (
    <div
      className="flex w-full flex-row justify-end"
      onKeyDown={(e) => {
        if (e.key === "Escape") {
          setIsOpen(false);
        }
      }}
    >
      <AnimatePresence mode="wait">
        {isOpen && (
          <motion.div
            {...pageAnimationProps}
            className={`fixed top-0 left-0 h-screen w-[50vw] overflow-y-auto bg-mist-800`}
          >
            <div className="flex justify-end p-4">
              <button
                className={`flex flex-row text-sky-500 hover:text-sky-400`}
                onClick={() => setIsOpen(false)}
              >
                <ChevronLeft size={25} />
                <span>閉じる</span>
              </button>
            </div>
            {drawerContent}
          </motion.div>
        )}
      </AnimatePresence>

      <div
        className={`min-h-screen transition-all duration-200 ${isOpen ? "w-[50vw]" : "w-full"}`}
      >
        {children({
          openDrawer: (id: string, content: React.ReactNode) => {
            setId(id);
            setDrawerContent(content);

            setIsOpen(true);
          },
          closeDrawer: () => {
            setIsOpen(false);
            setId(null);
          },
          id,
          isOpen,
        })}
      </div>
    </div>
  );
}
