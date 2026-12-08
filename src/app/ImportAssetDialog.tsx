import { useMemo, useState } from 'react';
import { markdownAttributedImage, type ImageAttributes } from '../sourceInsert';
import { useApi } from './api';
import { Banner, Dialog, message } from './ui';

export function ImportAssetDialog({
  path,
  onClose,
  onInsert,
}: {
  path: string;
  onClose: () => void;
  onInsert: (markdownBlock: string) => void;
}) {
  const api = useApi();
  const [fileName, setFileName] = useState('');
  const [destination, setDestination] = useState('');
  const [alt, setAlt] = useState('');
  const [width, setWidth] = useState('');
  const [alignment, setAlignment] = useState<ImageAttributes['alignment']>();
  const [caption, setCaption] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [copied, setCopied] = useState(false);

  async function onPickFile(file: File | null) {
    if (!file) return;
    setError('');
    setCopied(false);
    setBusy(true);
    try {
      if (file.size === 0 || file.size > 16 * 1024 * 1024) {
        throw new Error('Image must be between 1 byte and 16 MiB.');
      }
      const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
      const dest = await api.importDocumentAsset(path, bytes);
      setFileName(file.name);
      setDestination(dest);
      if (!alt.trim()) {
        setAlt(file.name.replace(/\.[^.]+$/, '').replace(/[_-]+/g, ' ').trim() || 'Image');
      }
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  const preview = useMemo<{ ok: true; text: string } | { ok: false; error: string } | null>(() => {
    if (!destination) return null;
    try {
      const w = width.trim() ? Number(width) : undefined;
      const text = markdownAttributedImage(destination, alt, {
        width: w,
        alignment,
        caption: caption.trim() ? caption : undefined,
      });
      return { ok: true, text };
    } catch (e) {
      return { ok: false, error: message(e) };
    }
  }, [destination, alt, width, alignment, caption]);

  return (
    <Dialog
      title="Import image"
      onClose={onClose}
      footer={
        <>
          <button type="button" className="pl-btn" onClick={onClose}>
            Close
          </button>
          {destination && (
            <button
              type="button"
              className="pl-btn pl-btn-primary"
              disabled={busy || !preview?.ok}
              onClick={() => {
                if (preview?.ok) onInsert(preview.text);
              }}
            >
              Insert into document
            </button>
          )}
        </>
      }
    >
      <p className="pl-muted">
        Imports a PNG, JPEG or GIF (up to 16 MiB) into your workspace’s private assets folder. Inserting an image switches to Source view so attributes and relative paths are preserved without loss.
      </p>

      <div className="pl-actions-row" style={{ marginTop: 0, marginBottom: 'var(--space-3)' }}>
        <label className="pl-btn pl-file-btn">
          <span>{busy ? 'Importing…' : fileName ? `Replace (${fileName})` : 'Choose image file'}</span>
          <input
            data-autofocus
            type="file"
            accept=".png,.jpg,.jpeg,.gif"
            disabled={busy}
            onChange={(e) => {
              const file = e.target.files?.[0] ?? null;
              e.target.value = '';
              void onPickFile(file);
            }}
          />
        </label>
      </div>

      {error && <Banner tone="danger">{error}</Banner>}

      {destination && (
        <>
          <Banner tone="success">
            Imported as <span className="pl-mono">{destination}</span>
          </Banner>

          <label className="pl-field">
            <span>Image description (required)</span>
            <input value={alt} onChange={(e) => setAlt(e.target.value)} placeholder="Describe what the image shows" />
          </label>

          <div className="pl-form-row">
            <label className="pl-field">
              <span>Width % (optional, 1–100)</span>
              <input type="number" min={1} max={100} value={width} onChange={(e) => setWidth(e.target.value)} placeholder="e.g. 75" />
            </label>
            <label className="pl-field">
              <span>Alignment</span>
              <select value={alignment ?? ''} onChange={(e) => setAlignment((e.target.value || undefined) as ImageAttributes['alignment'])}>
                <option value="">Default</option>
                <option value="left">Left</option>
                <option value="centre">Centre</option>
                <option value="right">Right</option>
              </select>
            </label>
          </div>

          <label className="pl-field">
            <span>Caption (optional)</span>
            <input value={caption} onChange={(e) => setCaption(e.target.value)} placeholder="Figure 1: Hand-rub steps" />
          </label>

          {preview && !preview.ok && <Banner tone="warn">{preview.error}</Banner>}

          {preview?.ok && (
            <div>
              <label className="pl-field" style={{ marginBottom: 'var(--space-2)' }}>
                <span>Markdown reference</span>
                <input readOnly value={preview.text} className="pl-mono" />
              </label>
              {navigator.clipboard?.writeText && (
                <button
                  type="button"
                  className="pl-btn pl-btn-small"
                  onClick={() => {
                    void navigator.clipboard.writeText(preview.text).then(
                      () => setCopied(true),
                      () => setCopied(false),
                    );
                  }}
                >
                  {copied ? 'Copied reference' : 'Copy reference'}
                </button>
              )}
            </div>
          )}
        </>
      )}
    </Dialog>
  );
}
