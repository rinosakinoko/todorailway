import React, { useState } from "react";

import { ModalWindow } from "./ModalWindow";

type ConfirmButtonColor = "red" | "sky" | "yellow";

export default function GuardedButton({
  children,
  className,
  onClick,
  confirmMessage,
  confirmButtonLabel,
  cancelButtonLabel,
  disabled,
  confirmButtonColor,
}: {
  children: React.ReactNode;
  className?: string;
  onClick: () => void;
  confirmMessage?: React.ReactNode;
  confirmButtonLabel?: React.ReactNode;
  cancelButtonLabel?: React.ReactNode;
  disabled?: boolean;
  confirmButtonColor: ConfirmButtonColor;
}) {
  const [isOpen, setIsOpen] = useState(false);
  const derivedConfirmButtonStyle = confirmButtonColor
    ? deriveConfirmButtonStyle(confirmButtonColor)
    : "";

  return (
    <>
      <button
        className={className}
        onClick={() => setIsOpen(true)}
        disabled={disabled}
      >
        {children}
      </button>
      <ModalWindow isOpen={isOpen} onRequestClose={() => setIsOpen(false)}>
        <div className="flex flex-col items-center justify-center gap-5 p-5">
          <p className="font-bold">{confirmMessage || "Are you sure?"}</p>
          <div className="flex w-full flex-row gap-5">
            <button
              className={`w-1/2 rounded-lg border-2 p-2 font-bold text-gray-300 shadow-md transition-transform hover:translate-y-1 hover:rotate-2 active:scale-90 ${derivedConfirmButtonStyle}`}
              onClick={() => {
                setIsOpen(false);
                onClick();
              }}
            >
              {confirmButtonLabel || "Confirm"}
            </button>
            <button
              className={`w-1/2 rounded-lg border-2 border-gray-400 p-2 font-bold text-gray-300 shadow-md transition-transform hover:scale-105 active:scale-90`}
              onClick={() => setIsOpen(false)}
            >
              {cancelButtonLabel || "Cancel"}
            </button>
          </div>
        </div>
      </ModalWindow>
    </>
  );
}

function deriveConfirmButtonStyle(color: ConfirmButtonColor) {
  let style = "";
  switch (color) {
    case "red":
      style = " border-red-700 bg-red-700/50";
      return style;
    case "sky":
      style = " border-sky-600 bg-sky-600/50";
      return style;
    case "yellow":
      style = " border-yellow-500 bg-yellow-500/50";
      return style;
    default:
      return style;
  }
}
