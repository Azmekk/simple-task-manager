import { useHotkey } from "@tanstack/react-hotkeys";
import { useRef } from "react";

type SearchFieldProps = {
  placeholder: string;
  value: string;
  onChange: (value: string) => void;
};

export function SearchField({ placeholder, value, onChange }: SearchFieldProps) {
  const inputRef = useRef<HTMLInputElement>(null);
  useHotkey("Mod+F", () => inputRef.current?.focus());

  return (
    <input
      ref={inputRef}
      type="search"
      aria-label={placeholder}
      placeholder={placeholder}
      value={value}
      onChange={(event) => onChange(event.target.value)}
      className="h-11 w-52 rounded-xl bg-tile px-3.5 placeholder:text-muted"
    />
  );
}
