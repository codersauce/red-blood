import * as React from "react";

type Props = { title: string; count?: number; children: React.ReactNode };

export const Panel: React.FC<Props> = ({ title, count = 0, children }) => {
  const ref = React.useRef<HTMLDivElement>(null);
  // Runs once
  React.useEffect(() => {
    ref.current?.focus();
  }, []);
  return (
    <section ref={ref} aria-label={`${title} ${count}`}>
      <h1 className="title">{title}</h1>
      {count > 0 ? <Badge<number> value={count} /> : null}
      {children}
    </section>
  );
};

function Badge<T>({ value }: { value: T }): JSX.Element {
  return <span>{String(value)}</span>;
}
