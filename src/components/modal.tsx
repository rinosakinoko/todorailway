import { useState } from "react";
import Modal from "react-modal";

Modal.setAppElement("#root");

const ModalExample = () => {
  const [isOpen, setIsOpen] = useState(false);

  return (
    <>
      <button onClick={() => setIsOpen(true)}>モーダルを開く</button>

      <Modal
        isOpen={isOpen}
        onRequestClose={() => setIsOpen(false)}
        contentLabel="Example Modal"
      >
        <h2>モーダルの中身</h2>
        <button onClick={() => setIsOpen(false)}>閉じる</button>
      </Modal>
    </>
  );
};

export default ModalExample;
