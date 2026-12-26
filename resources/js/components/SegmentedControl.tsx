interface Props<Value extends string> {
    name: string;
    legend: string;
    options: { value: Value; label: string }[];
    value: Value;
    onChange: (value: Value) => void;
}

export default function SegmentedControl<Value extends string>({
    name,
    legend,
    options,
    value: selected,
    onChange,
}: Props<Value>) {
    return (
        <fieldset className="flex rounded-lg bg-violet-100 p-1 dark:bg-white/10">
            <legend className="sr-only">{legend}</legend>
            {options.map(({ value, label }) => (
                <label
                    key={value}
                    className="flex min-h-11 flex-1 cursor-pointer items-center justify-center rounded-md text-sm font-medium text-violet-950/70 has-checked:bg-white has-checked:text-violet-800 has-checked:shadow-sm has-focus-visible:outline-2 dark:text-[#A1A09A] dark:has-checked:bg-[#3E3E3A] dark:has-checked:text-[#EDEDEC]"
                >
                    <input
                        type="radio"
                        name={name}
                        value={value}
                        checked={selected === value}
                        onChange={() => onChange(value)}
                        className="sr-only"
                    />
                    {label}
                </label>
            ))}
        </fieldset>
    );
}
