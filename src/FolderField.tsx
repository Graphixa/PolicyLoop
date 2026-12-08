import { useState, type ReactNode } from 'react';
import { open } from '@tauri-apps/plugin-dialog';

/**
 * Folder chooser with a typed-path fallback. The resolved path is always shown as text
 * beneath the control so the administrator can confirm exactly what will be used.
 */
export function FolderField({
  label,
  value,
  onChange,
  disabled,
  placeholder,
  hint,
}: {
  label: string;
  value: string;
  onChange: (path: string) => void;
  disabled: boolean;
  placeholder?: string;
  /** Plain-language note under the label, e.g. who can see this folder. */
  hint?: ReactNode;
}) {
  const [error, setError] = useState('');
  const id = 'folder-' + label.toLowerCase().replace(/[^a-z]+/g, '-');
  return (
    <div className="folder-field">
      <label htmlFor={id} className="folder-label">
        {label}
      </label>
      {hint && (
        <p className="folder-hint" id={id + '-hint'}>
          {hint}
        </p>
      )}
      <div className="folder-row">
        <input
          id={id}
          value={value}
          onChange={(e) => onChange(e.target.value)}
          placeholder={placeholder}
          disabled={disabled}
          aria-describedby={hint ? id + '-hint' : undefined}
        />
        <button
          type="button"
          className="btn-secondary"
          disabled={disabled}
          onClick={async () => {
            setError('');
            try {
              const picked = await open({ directory: true, multiple: false, title: label });
              if (typeof picked === 'string') onChange(picked);
            } catch (e) {
              setError('Folder selection failed: ' + String(e));
            }
          }}
        >
          Choose folder…
        </button>
      </div>
      <p className="helper-text">{value ? 'Resolved path: ' + value : 'No folder chosen yet.'}</p>
      {error && <p role="alert">{error}</p>}
    </div>
  );
}
