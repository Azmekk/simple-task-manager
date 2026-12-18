import {
  closestCenter,
  DndContext,
  type DragEndEvent,
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import {
  SortableContext,
  sortableKeyboardCoordinates,
  useSortable,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { LineChart } from "@/components/LineChart";
import { cn } from "@/components/ui/classNames";
import { HISTORY_SECONDS, useLiveStore } from "@/state/liveStore";
import { moveResource, useResourceOrderStore } from "./resourceOrderStore";
import { findScaleMaximum, RESOURCES, type ResourceId } from "./resources";

type ResourceListProps = {
  selectedId: ResourceId;
  onSelect: (resourceId: ResourceId) => void;
};

/** Small graphs that can be dragged into another order. */
export function ResourceList({ selectedId, onSelect }: ResourceListProps) {
  const order = useResourceOrderStore((state) => state.order);
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 6 } }),
    useSensor(KeyboardSensor, {
      coordinateGetter: sortableKeyboardCoordinates,
      keyboardCodes: { start: ["Space"], cancel: ["Escape"], end: ["Space"] },
    }),
  );

  const handleDragEnd = ({ active, over }: DragEndEvent) => {
    if (over && active.id !== over.id) {
      moveResource(active.id as ResourceId, over.id as ResourceId);
    }
  };

  return (
    <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={handleDragEnd}>
      <SortableContext items={order} strategy={verticalListSortingStrategy}>
        <div className="flex w-60 shrink-0 flex-col gap-2.5">
          {order.map((resourceId) => (
            <ResourceListItem
              key={resourceId}
              resourceId={resourceId}
              isSelected={resourceId === selectedId}
              onSelect={() => onSelect(resourceId)}
            />
          ))}
        </div>
      </SortableContext>
    </DndContext>
  );
}

type ResourceListItemProps = {
  resourceId: ResourceId;
  isSelected: boolean;
  onSelect: () => void;
};

function ResourceListItem({ resourceId, isSelected, onSelect }: ResourceListItemProps) {
  const history = useLiveStore((state) => state.systemHistory);
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({
    id: resourceId,
  });
  const resource = RESOURCES[resourceId];
  const latest = history.at(-1);

  return (
    <button
      ref={setNodeRef}
      type="button"
      {...attributes}
      {...listeners}
      aria-pressed={isSelected}
      onClick={onSelect}
      style={{ transform: CSS.Translate.toString(transform), transition }}
      className={cn(
        "flex items-center justify-between gap-3 rounded-[14px] bg-tile px-3.5 py-3 text-left hover:bg-line/60",
        isSelected && "bg-picked hover:bg-picked",
        isDragging && "relative z-10 shadow-xl",
      )}
    >
      <span className="flex flex-col">
        <span className="text-muted">{resource.label}</span>
        <strong className="whitespace-nowrap font-semibold text-base tabular-nums">
          {latest && resource.format(latest)}
        </strong>
      </span>
      <LineChart
        label=""
        values={history.map(resource.read)}
        maximum={findScaleMaximum(resource, history)}
        capacity={HISTORY_SECONDS}
        className="h-9 w-16 shrink-0"
      />
    </button>
  );
}
