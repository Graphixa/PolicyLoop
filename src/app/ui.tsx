import { useEffect, useId, useRef, type ReactNode } from 'react';
import type { DocState } from './types';
import { stateLabel } from './labels';

export function StateChip({ state }: { state: DocState }) {
  return <span className={`pl-chip pl-chip-${state}`}>{stateLabel[state]}</span>;
}

export function Banner({ tone = 'info', children, actions }: { tone?: 'info' | 'warn' | 'danger' | 'success'; children: ReactNode; actions?: ReactNode }) {
  return (
    <div className={`pl-banner pl-banner-${tone}`} role={tone === 'danger' || tone === 'warn' ? 'alert' : 'status'}>
      <div className="pl-banner-text">{children}</div>
      {actions && <div className="pl-banner-actions">{actions}</div>}
    </div>
  );
}

export function Empty({ title, children, action }: { title: string; children?: ReactNode; action?: ReactNode }) {
  return (
    <div className="pl-empty">
      <h2>{title}</h2>
      {children && <p>{children}</p>}
      {action}
    </div>
  );
}

const focusable = 'button:not(:disabled), [href], input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex="-1"])';

/**
 * Modal dialog: labelled, closes on Escape, keeps Tab inside, and returns focus on close.
 * A `blocking` dialog has no close button and ignores Escape and outside clicks, so a decision is required.
 */
export function Dialog({ title, onClose, children, wide, footer, blocking }: { title: string; onClose: () => void; children: ReactNode; wide?: boolean; footer?: ReactNode; blocking?: boolean }) {
  const ref = useRef<HTMLDivElement>(null);
  const titleId = useId();
  useEffect(() => {
    const previous = document.activeElement as HTMLElement | null;
    const node = ref.current;
    node?.querySelector<HTMLElement>('[data-autofocus]')?.focus();
    if (node && !node.contains(document.activeElement)) {
      (node.querySelector<HTMLElement>(focusable) ?? node).focus();
    }
    return () => {
      if (previous && document.contains(previous)) previous.focus?.();
    };
  }, []);
  return (
    <div className="pl-scrim" onMouseDown={(e) => !blocking && e.target === e.currentTarget && onClose()}>
      <div
        ref={ref}
        tabIndex={-1}
        className={`pl-dialog${wide ? ' pl-dialog-wide' : ''}`}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        onKeyDown={(e) => {
          if (e.key === 'Escape') {
            e.stopPropagation();
            if (!blocking) onClose();
            return;
          }
          if (e.key === 'Tab' && ref.current) {
            const items = Array.from(ref.current.querySelectorAll<HTMLElement>(focusable));
            if (!items.length) {
              e.preventDefault();
              return;
            }
            const first = items[0];
            const last = items[items.length - 1];
            const current = document.activeElement as HTMLElement | null;
            if (e.shiftKey && (current === first || current === ref.current || !ref.current.contains(current))) {
              e.preventDefault();
              last.focus();
            } else if (!e.shiftKey && (current === last || !ref.current.contains(current))) {
              e.preventDefault();
              first.focus();
            }
          }
        }}
      >
        <header className="pl-dialog-head">
          <h2 id={titleId}>{title}</h2>
          {!blocking && (
            <button type="button" className="pl-btn pl-btn-quiet" aria-label="Close" onClick={onClose}>
              ×
            </button>
          )}
        </header>
        <div className="pl-dialog-body">{children}</div>
        {footer && <footer className="pl-dialog-foot">{footer}</footer>}
      </div>
    </div>
  );
}

export const message = (e: unknown) => (e instanceof Error ? e.message : String(e)).replace(/^Error:\s*/, '');
