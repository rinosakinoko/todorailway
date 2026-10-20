import { useSortable } from "@dnd-kit/react/sortable";
import { GripVertical } from "lucide-react";
import { PropsWithChildren } from "react";

export function SortableItem({
  children,
  style,
  id,
  index,
  ...params
}: PropsWithChildren<{ style?: string } & Parameters<typeof useSortable>[0]>) {
  const { ref, handleRef, isDragging } = useSortable({
    ...params,
    id,
    index,
  });

  return (
    <div ref={ref} className={style}>
      <button
        ref={handleRef}
        type="button"
        className={`${isDragging ? "cursor-grabbing" : "cursor-grab"} rounded-md px-1 py-2 hover:bg-black/30`}
      >
        <GripVertical size={16} />
      </button>
      {children}
    </div>
  );
}
