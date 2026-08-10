import { useState } from "react";
import Modal from "react-modal";

Modal.setAppElement("#root");

interface ButtonConfig {
  label: string;
  className?: string;
}
export default function ModalLauncher({
  children,
  openButtonCfg,
}: {
  children: ({ close }: { close: () => void }) => React.ReactNode;
  openButtonCfg?: ButtonConfig;
}) {
  const [isOpen, setIsOpen] = useState(false);

  return (
    <>
      <button
        onClick={() => setIsOpen(true)}
        className={openButtonCfg?.className}
      >
        {openButtonCfg?.label || "open modal"}
      </button>

      <Modal
        isOpen={isOpen}
        onRequestClose={() => setIsOpen(false)}
        contentLabel="Example Modal"
      >
        {children({
          close: () => setIsOpen(false),
        })}
      </Modal>
    </>
  );
}
