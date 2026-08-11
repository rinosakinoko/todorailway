import { ChevronDownCircle, ChevronRightCircle } from "lucide-react";
import { OpenFoldState } from "../utils/sortable";

export default function Foldable({
  children,
  openFoldState,
}: {
  children: (
    toggleButton: React.ReactNode,
  ) => [React.ReactNode, React.ReactNode];
  openFoldState: OpenFoldState;
}) {
  const childrenResult = children(
    <button onClick={openFoldState.toggleFoldState}>
      {openFoldState.isOpen ? <ChevronDownCircle /> : <ChevronRightCircle />}
    </button>,
  );
  return (
    <>
      {childrenResult[0]}
      {openFoldState.isOpen && childrenResult[1]}
    </>
  );
}
