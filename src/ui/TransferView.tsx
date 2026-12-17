import { useEffect, useRef, useState } from 'react';
import QRCode from 'qrcode';
import jsQR from 'jsqr';
import { QrAssembler, decodeBundle, encodeBundle, encodeRecordQr } from '../domain/codec';
import { matchesFromCsv, matchesToCsv, pitsToCsv } from '../domain/csv';
import { isComplete } from '../domain/validate';
import type { MatchRecord, PitRecord } from '../domain/types';

function download(name: string, text: string, type: string) {
  const url = URL.createObjectURL(new Blob([text], { type }));
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

const stamp = () => new Date().toISOString().slice(0, 16).replace(/[:T]/g, '-');

export function TransferView({ records, pits, eventCode, unexported, onImport, onExported }: {
  records: MatchRecord[];
  pits: PitRecord[];
  eventCode: string;
  unexported: number;
  onImport: (matches: MatchRecord[], pits: PitRecord[]) => Promise<string>;
  onExported: (ids: string[]) => Promise<void>;
}) {
  const [qrFor, setQrFor] = useState<MatchRecord | null>(null);
  const [scanning, setScanning] = useState(false);
  const [message, setMessage] = useState('');
  const complete = records.filter((r) => r.event_code === eventCode && isComplete(r));

  const exportFile = async () => {
    const mine = records.filter((r) => r.event_code === eventCode);
    const minePits = pits.filter((p) => p.event_code === eventCode);
    download(`scouting-${eventCode}-${stamp()}.json`, encodeBundle({ matches: mine, pits: minePits }), 'application/json');
    await onExported(mine.map((r) => r.record_id));
    setMessage(`Exportados ${mine.length} registros de match y ${minePits.length} de pit.`);
  };

  const importFile = async (file: File | undefined) => {
    if (!file) return;
    try {
      const text = await file.text();
      const msg = file.name.toLowerCase().endsWith('.csv')
        ? await onImport(matchesFromCsv(text), [])
        : await (async () => {
            const b = decodeBundle(text);
            return onImport(b.matches, b.pits);
          })();
      setMessage(msg);
    } catch (e) {
      setMessage(`No se importó: ${(e as Error).message}`);
    }
  };

  return (
    <section className="view">
      <h2>Pasar datos · {eventCode}</h2>
      <p className={`badge ${unexported ? 'warn' : 'ok'}`} data-testid="unexported">
        {unexported ? `${unexported} registros sin exportar en este iPad` : 'Todo lo de este iPad ya se exportó'}
      </p>
      {message ? <p className="message" data-testid="transfer-message">{message}</p> : null}

      <div className="cols2">
        <div className="card">
          <h3>Enviar</h3>
          <button type="button" className="primary" data-testid="export-file" onClick={() => void exportFile()}>Exportar archivo (.json, con fotos)</button>
          <button type="button" data-testid="export-csv" onClick={() => download(`scouting-${eventCode}-match-${stamp()}.csv`, matchesToCsv(records.filter((r) => r.event_code === eventCode)), 'text/csv')}>
            CSV de matches
          </button>
          <button type="button" onClick={() => download(`scouting-${eventCode}-pit-${stamp()}.csv`, pitsToCsv(pits.filter((p) => p.event_code === eventCode)), 'text/csv')}>
            CSV de pit
          </button>
          <h4>QR por registro (sin fotos)</h4>
          <ul className="record-list compact">
            {complete.map((r) => (
              <li key={r.record_id}>
                <span className="rl-main">{r.match_label} · {r.team_number}</span>
                <button type="button" data-testid="show-qr" onClick={() => setQrFor(r)}>Mostrar QR</button>
              </li>
            ))}
          </ul>
        </div>
        <div className="card">
          <h3>Recibir</h3>
          <button type="button" className="primary" data-testid="scan-qr" onClick={() => setScanning(true)}>Escanear QR con la cámara</button>
          <label className="file-btn">
            Importar archivo (.json o .csv de la plantilla)
            <input data-testid="import-file" type="file" accept=".json,.csv,application/json,text/csv" hidden onChange={(e) => void importFile(e.target.files?.[0])} />
          </label>
        </div>
      </div>

      {qrFor ? <QrModal record={qrFor} onClose={() => { void onExported([qrFor.record_id]); setQrFor(null); }} /> : null}
      {scanning ? (
        <Scanner
          onRecord={async (r) => setMessage(await onImport([r], []))}
          onClose={() => setScanning(false)}
        />
      ) : null}
    </section>
  );
}

function QrModal({ record, onClose }: { record: MatchRecord; onClose: () => void }) {
  const parts = encodeRecordQr(record);
  const [i, setI] = useState(0);
  const [src, setSrc] = useState('');
  useEffect(() => {
    void QRCode.toDataURL(parts[i], { errorCorrectionLevel: 'M', margin: 2, width: 520 }).then(setSrc);
  }, [i, parts.join('')]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <div className="modal" role="dialog" data-testid="qr-modal">
      <div className="modal-body">
        <h3>{record.match_label} · {record.team_number} — parte {i + 1} de {parts.length}</h3>
        {src ? <img src={src} alt={`QR parte ${i + 1}`} data-testid="qr-image" data-payload={parts[i]} /> : null}
        <div className="row">
          <button type="button" disabled={i === 0} onClick={() => setI(i - 1)}>Anterior</button>
          <button type="button" disabled={i === parts.length - 1} onClick={() => setI(i + 1)}>Siguiente</button>
          <button type="button" className="primary" onClick={onClose}>Listo</button>
        </div>
      </div>
    </div>
  );
}

function Scanner({ onRecord, onClose }: { onRecord: (r: MatchRecord) => Promise<void>; onClose: () => void }) {
  const video = useRef<HTMLVideoElement>(null);
  const onRecordRef = useRef(onRecord);
  onRecordRef.current = onRecord;
  const [status, setStatus] = useState('Apunta la cámara al QR');
  useEffect(() => {
    const asm = new QrAssembler();
    const seen = new Set<string>();
    let stream: MediaStream | null = null;
    let raf = 0;
    const canvas = document.createElement('canvas');
    const tick = () => {
      const v = video.current;
      if (v && v.readyState >= 2) {
        canvas.width = v.videoWidth;
        canvas.height = v.videoHeight;
        const ctx = canvas.getContext('2d', { willReadFrequently: true })!;
        ctx.drawImage(v, 0, 0);
        const img = ctx.getImageData(0, 0, canvas.width, canvas.height);
        const code = jsQR(img.data, img.width, img.height);
        if (code && !seen.has(code.data)) {
          seen.add(code.data);
          try {
            const rec = asm.add(code.data);
            const id = code.data.split('|')[1];
            const p = asm.progress(id);
            if (rec) void onRecordRef.current(rec).then(() => setStatus(`Recibido ${rec.match_label} · ${rec.team_number}. Escanea el siguiente o cierra.`));
            else if (p) setStatus(`Parte ${p.have} de ${p.total} leída; muestra la siguiente`);
          } catch (e) {
            setStatus((e as Error).message);
          }
        }
      }
      raf = requestAnimationFrame(tick);
    };
    navigator.mediaDevices
      ?.getUserMedia({ video: { facingMode: 'environment' } })
      .then((s) => {
        stream = s;
        if (video.current) {
          video.current.srcObject = s;
          void video.current.play();
        }
        raf = requestAnimationFrame(tick);
      })
      .catch(() => setStatus('No hay permiso de cámara. Usa el archivo .json.'));
    return () => {
      cancelAnimationFrame(raf);
      stream?.getTracks().forEach((t) => t.stop());
    };
  }, []);
  return (
    <div className="modal" role="dialog" data-testid="scanner">
      <div className="modal-body">
        <video ref={video} playsInline muted className="scanner-video" />
        <p>{status}</p>
        <button type="button" className="primary" onClick={onClose}>Cerrar</button>
      </div>
    </div>
  );
}
