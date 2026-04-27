import Modal from "react-modal";

Modal.setAppElement("#root");

export default function Loading({ isLoading }: { isLoading: boolean }) {
  return (
    <>
      <Modal isOpen={isLoading} contentLabel="loading">
        <h2>Loading...</h2>
      </Modal>
    </>
  );
}
