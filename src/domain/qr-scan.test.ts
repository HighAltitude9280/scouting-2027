import { describe, expect, it } from 'vitest';
import QRCode from 'qrcode';
import jsQR from 'jsqr';
import { PNG } from 'pngjs';
import { QrAssembler, encodeRecordQr } from './codec';
import { newMatchRecord } from './records';
import type { MatchRecord, Shot } from './types';

// Renders each QR part the same way the app does (level M, 520 px), decodes the
// pixels with jsQR (the scanner the app uses), and rebuilds the record.
async function scan(text: string): Promise<string | null> {
  const buf = await QRCode.toBuffer(text, { errorCorrectionLevel: 'M', margin: 2, width: 520, type: 'png' });
  const png = PNG.sync.read(buf);
  return jsQR(new Uint8ClampedArray(png.data), png.width, png.height)?.data ?? null;
}

function heavyRecord(): MatchRecord {
  const r = newMatchRecord({ event_code: 'MXTOQ', scout_name: 'Ana Sofía' }, () => 'b1c2d3e4-0000-4000-8000-000000000001', () => 1_766_000_000_000);
  const shots: Shot[] = Array.from({ length: 60 }, (_, i) => ({ t: 1_766_000_000_000 + i * 1700, phase: i < 8 ? 'auto' : 'teleop', made: i % 3 !== 0, piece: i % 3 ? 'pollen' : null }));
  return { ...r, match_label: 'Q27', alliance: 'blue', team_number: 24094, auto_start_tile: 'C2', shots, notes: 'Defiende fuerte; se atoró en el muro dos veces. '.repeat(6) };
}

describe('QR transfer through real images', () => {
  it('a heavy record splits into several QR images that jsQR reads back losslessly', async () => {
    const r = heavyRecord();
    const parts = encodeRecordQr(r);
    expect(parts.length).toBeGreaterThan(0);
    const asm = new QrAssembler();
    let out: MatchRecord | null = null;
    for (const p of [...parts].reverse()) {
      const read = await scan(p);
      expect(read).toBe(p);
      out = asm.add(read!) ?? out;
    }
    expect(out).toEqual(r);
  });

  it('a forced multi-part split also scans and reassembles', async () => {
    const r = heavyRecord();
    const parts = encodeRecordQr(r, 200);
    expect(parts.length).toBeGreaterThan(1);
    const asm = new QrAssembler();
    let out: MatchRecord | null = null;
    for (const p of parts) out = asm.add((await scan(p))!) ?? out;
    expect(out).toEqual(r);
  });
});
