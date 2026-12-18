import { ToggleGroup } from "radix-ui";
import { cn } from "./classNames";

type Option<Value extends string> = { value: Value; label: string };

type SegmentedControlProps<Value extends string> = {
  label: string;
  options: readonly Option<Value>[];
  value: Value;
  onChange: (value: Value) => void;
  className?: string;
};

export function SegmentedControl<Value extends string>({
  label,
  options,
  value,
  onChange,
  className,
}: SegmentedControlProps<Value>) {
  // Radix reports an empty value when the active option is pressed again.
  const handleChange = (newValue: string) => {
    const option = options.find((candidate) => candidate.value === newValue);
    if (option) {
      onChange(option.value);
    }
  };

  return (
    <ToggleGroup.Root
      type="single"
      aria-label={label}
      value={value}
      onValueChange={handleChange}
      className={cn("flex gap-1 rounded-xl bg-tile p-1", className)}
    >
      {options.map((option) => (
        <ToggleGroup.Item
          key={option.value}
          value={option.value}
          className="h-9 rounded-[9px] px-3.5 font-medium transition-colors hover:bg-line/50 data-[state=on]:bg-card"
        >
          {option.label}
        </ToggleGroup.Item>
      ))}
    </ToggleGroup.Root>
  );
}
