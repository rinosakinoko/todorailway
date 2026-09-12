import React, { useState } from "react";

import { ModalWindow } from "./ModalWindow";
import { ButtonColor, FrameButton, FrameConfirmButton } from "./Button";

export default function GuardedButton({
  children,
  className,
  onClick,
  confirmMessage,
  confirmButtonLabel,
  cancelButtonLabel,
  disabled,
  confirmButtonColor,
  id,
}: {
  children: React.ReactNode;
  className?: string;
  onClick: () => void;
  confirmMessage?: React.ReactNode;
  confirmButtonLabel?: React.ReactNode;
  cancelButtonLabel?: React.ReactNode;
  disabled?: boolean;
  confirmButtonColor: ButtonColor;
  id?: string;
}) {
  const [isOpen, setIsOpen] = useState(false);

  return (
    <>
      <button
        className={className}
        onClick={() => setIsOpen(true)}
        disabled={disabled}
        id={id}
      >
        {children}
      </button>
      <ModalWindow isOpen={isOpen} onRequestClose={() => setIsOpen(false)}>
        <div className="flex flex-col items-center justify-center gap-5 p-5">
          <p className="font-bold">{confirmMessage || "Are you sure?"}</p>
          <div className="flex w-full flex-row gap-5">
            <FrameConfirmButton
              color={confirmButtonColor}
              onClick={() => {
                setIsOpen(false);
                onClick();
              }}
            >
              {confirmButtonLabel || "Confirm"}
            </FrameConfirmButton>
            <FrameButton
              color={"white"}
              onClick={() => {
                setIsOpen(false);
              }}
            >
              {cancelButtonLabel || "Cancel"}
            </FrameButton>
          </div>
        </div>
      </ModalWindow>
    </>
  );
}
