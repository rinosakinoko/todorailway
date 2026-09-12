import Modal from "react-modal";

export default function Loading({ isLoading }: { isLoading: boolean }) {
  return (
    <>
      <Modal isOpen={isLoading} contentLabel="loading">
        <h2>Loading...</h2>
      </Modal>
    </>
  );
}
