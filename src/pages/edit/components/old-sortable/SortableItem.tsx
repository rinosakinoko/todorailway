import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { GripVertical } from "lucide-react";

export default function SortableItem({
  children,
  id,
  opacity,
}: {
  children: (dragHandle: React.ReactNode) => React.ReactNode;
  id: string;
  opacity?: number;
}) {
  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    transition,
    isDragging,
  } = useSortable({
    id,
    transition: { duration: 200, easing: "cubic-bezier(0.25, 1, 0.5, 1)" },
  });

  const handleStyle = {
    cursor: isDragging ? "grabbing" : "grab",
    padding: "4px",
  };
  const sortableItemStyle = {
    opacity: opacity ? opacity : isDragging ? 0 : 1,
    transform: CSS.Transform.toString(transform),
    transition,
  };
  return (
    <div ref={setNodeRef} style={sortableItemStyle}>
      {children(
        <button {...attributes} {...listeners} style={handleStyle}>
          <GripVertical size={16} />
        </button>,
      )}
    </div>
  );
}

export function DummyDragHandle() {
  return (
    <button
      style={{
        cursor: "grabbing",
        marginRight: "12px",
        padding: "4px",
      }}
    >
      <GripVertical size={16} />
    </button>
  );
}
