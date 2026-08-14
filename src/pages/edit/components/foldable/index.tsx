import _useFoldables from "./logic";

interface PropsForChildren<T> {
  item: T;
  isOpen: boolean;
  toggleFoldState: () => void;
}
export default function FoldableItems<T extends object>({
  children,
  forceCloseAll = false,
  items,
  getIdForFoldableItem: getId,
}: {
  children: (props: PropsForChildren<T>) => React.ReactNode;
  forceCloseAll?: boolean;
  items: T[];
  getIdForFoldableItem: (item: T) => string | undefined;
}) {
  const p = _useFoldables(items, getId, forceCloseAll);
  return (
    <>
      {items.map((item) => {
        const isOpen = p.isOpen(item);
        const toggleFoldState = () => p.toggleFoldState(item);
        return children({ item, isOpen, toggleFoldState });
      })}
    </>
  );
}
