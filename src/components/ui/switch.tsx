import { Switch as SwitchPrimitive } from "radix-ui";
import type { ComponentProps } from "react";
import { cn } from "./classNames";

export function Switch({ className, ...props }: ComponentProps<typeof SwitchPrimitive.Root>) {
  return (
    <SwitchPrimitive.Root
      className={cn(
        "h-8 w-14 shrink-0 rounded-[10px] bg-line p-1 transition-colors data-[state=checked]:bg-hot disabled:opacity-50",
        className,
      )}
      {...props}
    >
      <SwitchPrimitive.Thumb className="block size-6 rounded-[7px] bg-white transition-transform duration-250 ease-spring data-[state=checked]:translate-x-6" />
    </SwitchPrimitive.Root>
  );
}
