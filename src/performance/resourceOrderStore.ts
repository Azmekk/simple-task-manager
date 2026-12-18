import { arrayMove } from "@dnd-kit/sortable";
import { z } from "zod";
import { create } from "zustand";
import { persist } from "zustand/middleware";
import { RESOURCE_IDS, type ResourceId } from "./resources";

type ResourceOrderState = { order: ResourceId[] };

const savedStateSchema = z.object({
  order: z
    .array(z.enum(RESOURCE_IDS))
    .refine((order) => new Set(order).size === RESOURCE_IDS.length),
});

export const useResourceOrderStore = create<ResourceOrderState>()(
  persist((): ResourceOrderState => ({ order: [...RESOURCE_IDS] }), {
    name: "resource-order",
    merge: (savedState, currentState) =>
      savedStateSchema.safeParse(savedState).data ?? currentState,
  }),
);

export function moveResource(movedId: ResourceId, targetId: ResourceId) {
  useResourceOrderStore.setState(({ order }) => ({
    order: arrayMove(order, order.indexOf(movedId), order.indexOf(targetId)),
  }));
}
