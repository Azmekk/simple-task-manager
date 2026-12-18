import { type ClassValue, clsx } from "clsx";
import { twMerge } from "tailwind-merge";

/** Joins class names and lets later Tailwind classes win. */
export function cn(...classNames: ClassValue[]) {
  return twMerge(clsx(classNames));
}
