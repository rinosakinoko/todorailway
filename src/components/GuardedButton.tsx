import React, { useState } from "react";
import Modal from "react-modal";
import GlassCard from "./GlassCard";
import WithTip from "./WithTip";

export default function GuardedButton({
  children,
  className,
  onClick,
  confirmMessage,
  confirmButtonLabel,
  cancelButtonLabel,
  disabled,
}: {
  children: React.ReactNode;
  className?: string;
  onClick: () => void;
  confirmMessage?: React.ReactNode;
  confirmButtonLabel?: React.ReactNode;
  cancelButtonLabel?: React.ReactNode;
  disabled?: boolean;
}) {
  const [isOpen, setIsOpen] = useState(false);
  return (
    <>
      <button
        className={className}
        onClick={() => setIsOpen(true)}
        disabled={disabled}
      >
        {children}
      </button>
      <Modal
        isOpen={isOpen}
        onRequestClose={() => setIsOpen(false)}
        className={"w-80 bg-none outline-none"}
        overlayClassName={
          "bg-gray-200/10 backdrop-blur-xs fixed inset-0 flex items-center justify-center"
        }
      >
        <GlassCard
          className="flex flex-col items-center justify-center gap-5 p-5"
          radius={15}
        >
          <p className="font-bold">{confirmMessage || "Are you sure?"}</p>
          <div className="flex w-full flex-row gap-5">
            <button
              className="w-1/2 rounded-xl bg-red-600 p-2 font-bold text-white shadow-md transition-transform hover:translate-y-1 hover:rotate-2 hover:bg-red-500 active:scale-90"
              onClick={() => {
                setIsOpen(false);
                onClick();
              }}
            >
              {confirmButtonLabel || "Confirm"}
            </button>
            <button
              className="w-1/2 rounded-xl bg-gray-300 p-2 font-bold text-gray-700 shadow-md transition-transform hover:bg-gray-200 active:scale-90"
              onClick={() => setIsOpen(false)}
            >
              {cancelButtonLabel || "Cancel"}
            </button>
          </div>
        </GlassCard>
      </Modal>
    </>
  );
}
