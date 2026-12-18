import { cva, type VariantProps } from "class-variance-authority";
import { Slot } from "radix-ui";
import type { ComponentProps } from "react";
import { cn } from "./classNames";

const buttonVariants = cva(
  "inline-flex shrink-0 items-center justify-center gap-2 rounded-xl font-semibold transition-[background-color,scale,opacity] duration-150 ease-spring active:scale-95 disabled:pointer-events-none disabled:opacity-50 [&_svg]:size-4",
  {
    variants: {
      variant: {
        primary: "bg-primary text-primary-foreground hover:opacity-85",
        danger: "bg-primary text-primary-foreground hover:bg-[#c2340a] hover:text-white",
        quiet: "bg-line/60 font-medium hover:bg-line",
        ghost: "font-medium hover:bg-line/50",
      },
      size: {
        small: "h-8 rounded-lg px-3",
        medium: "h-11 px-4",
        icon: "size-9 rounded-lg",
      },
    },
    defaultVariants: { variant: "primary", size: "medium" },
  },
);

type ButtonProps = ComponentProps<"button"> &
  VariantProps<typeof buttonVariants> & { asChild?: boolean };

export function Button({ className, variant, size, asChild, ...props }: ButtonProps) {
  const Component = asChild ? Slot.Root : "button";
  return (
    <Component
      type={asChild ? undefined : "button"}
      className={cn(buttonVariants({ variant, size }), className)}
      {...props}
    />
  );
}
