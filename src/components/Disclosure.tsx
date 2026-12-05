import type { ReactNode } from "react";

type Props = {
  title: string;
  children: ReactNode;
};

/** Accessible progressive-disclosure section built on native <details>. */
export default function Disclosure({ title, children }: Props) {
  return (
    <details className="disclosure">
      <summary className="disclosure-summary">
        <span>{title}</span>
        <span className="disclosure-chevron" aria-hidden="true">⌄</span>
      </summary>
      <div className="disclosure-body">{children}</div>
    </details>
  );
}