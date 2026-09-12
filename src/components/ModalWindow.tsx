import Modal from "react-modal";

export function ModalWindow({
  isOpen,
  onRequestClose,
  className,
  children,
}: React.PropsWithChildren<{
  isOpen: boolean;
  onRequestClose: () => void;
  className?: string;
}>) {
  return (
    <Modal
      isOpen={isOpen}
      onRequestClose={onRequestClose}
      className={
        className ||
        "max-h-full max-w-10/12 min-w-80 overflow-visible bg-none pb-10 outline-none"
      }
      overlayClassName={
        "bg-gray-800/10 backdrop-blur-xs fixed inset-0 flex items-center justify-center overflow-y-auto z-999999"
      }
    >
      {children}
    </Modal>
  );
}
