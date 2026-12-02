import { useSortable } from "@dnd-kit/react/sortable";
import { GripVertical } from "lucide-react";

export function SortableItem({
  children,
  id,
  index,
  ...params
}: Parameters<typeof useSortable>[0] & {
  children: (_dragHandle: React.ReactNode) => React.ReactNode;
}) {
  const { ref, handleRef, isDragging } = useSortable({
    ...params,
    id,
    index,
  });

  return (
    <li ref={ref} key={id}>
      {children(
        <button
          ref={handleRef}
          type="button"
          className={`${isDragging ? "cursor-grabbing" : "cursor-grab"} rounded-md px-1 py-2 hover:bg-black/30`}
        >
          <GripVertical size={16} />
        </button>,
      )}
    </li>
  );
}
