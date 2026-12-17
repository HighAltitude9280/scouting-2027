import type { ReactNode } from 'react';

export interface FieldDef {
  key: string;
  label: string;
  type: string;
  required?: boolean;
  values?: string[];
  value_labels?: string[];
  min?: number;
  max?: number;
  help?: string;
}

const COLS = ['A', 'B', 'C', 'D', 'E', 'F'];

export function TileGrid({ value, onChange, testId }: { value: string | null; onChange: (v: string | null) => void; testId: string }) {
  return (
    <div className="tile-grid" data-testid={testId}>
      <div className="tile-row">
        <span className="tile-axis" />
        {COLS.map((c) => <span key={c} className="tile-axis">{c}</span>)}
      </div>
      {[6, 5, 4, 3, 2, 1].map((row) => (
        <div className="tile-row" key={row}>
          <span className="tile-axis">{row}</span>
          {COLS.map((c) => {
            const id = `${c}${row}`;
            return (
              <button
                key={id}
                type="button"
                className={`tile ${value === id ? 'on' : ''}`}
                aria-label={`Casilla ${id}`}
                aria-pressed={value === id}
                onClick={() => onChange(value === id ? null : id)}
              >
                {value === id ? '●' : ''}
              </button>
            );
          })}
        </div>
      ))}
      <div className="tile-foot">↓ mesa de anotación</div>
    </div>
  );
}

export function Stepper({ value, onChange, label, testId }: { value: number; onChange: (n: number) => void; label: string; testId: string }) {
  return (
    <div className="stepper" data-testid={testId}>
      <button type="button" className="step minus" aria-label={`Menos ${label}`} onClick={() => onChange(Math.max(0, value - 1))}>−</button>
      <span className="step-value" data-testid={`${testId}-value`}>{value}</span>
      <button type="button" className="step plus" aria-label={`Más ${label}`} onClick={() => onChange(value + 1)}>+</button>
    </div>
  );
}

function Choice<T extends string | number | boolean>({ options, value, onChange, testId }: {
  options: { value: T; label: string }[];
  value: T | null;
  onChange: (v: T | null) => void;
  testId: string;
}) {
  return (
    <div className="choice" data-testid={testId} role="group">
      {options.map((o) => (
        <button
          key={String(o.value)}
          type="button"
          className={`opt ${value === o.value ? 'on' : ''}`}
          aria-pressed={value === o.value}
          onClick={() => onChange(value === o.value ? null : o.value)}
        >
          {o.label}
        </button>
      ))}
    </div>
  );
}

/** Generic input for one schema field. */
export function FieldInput({ field, value, onChange }: { field: FieldDef; value: unknown; onChange: (v: unknown) => void }) {
  const testId = `f-${field.key}`;
  let input: ReactNode;
  switch (field.type) {
    case 'bool':
      input = <Choice testId={testId} value={value as boolean | null} onChange={onChange} options={[{ value: true, label: 'Sí' }, { value: false, label: 'No' }]} />;
      break;
    case 'enum':
      input = (
        <Choice
          testId={testId}
          value={value as string | null}
          onChange={onChange}
          options={(field.values ?? []).map((v, i) => ({ value: v, label: field.value_labels?.[i] ?? v }))}
        />
      );
      break;
    case 'int_range': {
      const opts = [];
      for (let n = field.min ?? 1; n <= (field.max ?? 5); n++) opts.push({ value: n, label: String(n) });
      input = <Choice testId={testId} value={value as number | null} onChange={onChange} options={opts} />;
      break;
    }
    case 'multi_enum': {
      const cur = (value as string[]) ?? [];
      input = (
        <div className="choice" data-testid={testId}>
          {(field.values ?? []).map((v, i) => (
            <button
              key={v}
              type="button"
              className={`opt ${cur.includes(v) ? 'on' : ''}`}
              aria-pressed={cur.includes(v)}
              onClick={() => onChange(cur.includes(v) ? cur.filter((x) => x !== v) : [...cur, v])}
            >
              {field.value_labels?.[i] ?? v}
            </button>
          ))}
        </div>
      );
      break;
    }
    case 'int':
      if (field.key === 'team_number') {
        input = (
          <input
            data-testid={testId}
            inputMode="numeric"
            value={value == null ? '' : String(value)}
            onChange={(e) => onChange(e.target.value.trim() === '' ? null : Number(e.target.value))}
          />
        );
        break;
      }
      input = <Stepper testId={testId} label={field.label} value={(value as number) ?? 0} onChange={onChange} />;
      break;
    case 'tile':
      input = <TileGrid testId={testId} value={value as string | null} onChange={onChange} />;
      break;
    case 'text':
      input = <textarea data-testid={testId} value={(value as string) ?? ''} onChange={(e) => onChange(e.target.value)} rows={3} />;
      break;
    case 'float':
      input = (
        <input
          data-testid={testId}
          inputMode="decimal"
          value={value == null ? '' : String(value)}
          onChange={(e) => onChange(e.target.value.trim() === '' ? null : Number(e.target.value))}
        />
      );
      break;
    case 'int_list':
    case 'float_list':
    case 'string_list':
      input = (
        <input
          data-testid={testId}
          placeholder="separados por ;"
          defaultValue={((value as unknown[]) ?? []).join(';')}
          onBlur={(e) => {
            const parts = e.target.value.split(';').map((s) => s.trim()).filter(Boolean);
            onChange(field.type === 'string_list' ? parts : parts.map(Number).filter((n) => Number.isFinite(n)));
          }}
        />
      );
      break;
    default:
      input = <input data-testid={testId} value={(value as string) ?? ''} onChange={(e) => onChange(e.target.value)} />;
  }
  const body = (
    <>
      <span className="field-label" id={`${testId}-label`}>
        {field.label}
        {field.required ? <span className="req"> *</span> : null}
      </span>
      {input}
      {field.help ? <span className="help">{field.help}</span> : null}
    </>
  );
  // Only text-like inputs get a <label>: wrapping buttons in one would make a tap on
  // the field name press the first option.
  const isText = ['text', 'float', 'int_list', 'float_list', 'string_list', 'string'].includes(field.type) || field.key === 'team_number';
  return isText
    ? <label className={`field type-${field.type}`}>{body}</label>
    : <div className={`field type-${field.type}`} role="group" aria-labelledby={`${testId}-label`}>{body}</div>;
}
