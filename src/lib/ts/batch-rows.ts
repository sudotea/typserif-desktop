import { detectDelimiter, padRows, parseCsv } from "./data-table/csv";

export interface BatchTable {
  columns: string[];
  rows: Record<string, string>[];
}

const MAX_NAME_LENGTH = 120;
const PLACEHOLDER = /\{([^{}]+)\}/g;

function columnNames(header: string[]): string[] {
  const used = new Set<string>();
  return header.map((cell, index) => {
    const base = cell.trim() || `column-${index + 1}`;
    let name = base;
    for (let copy = 2; used.has(name); copy++) name = `${base}-${copy}`;
    used.add(name);
    return name;
  });
}

export function readBatchTable(text: string): BatchTable {
  const withoutMark = text.replace(/^\uFEFF/, "");
  const [header = [], ...body] = padRows(parseCsv(withoutMark, detectDelimiter(withoutMark)));
  const columns = columnNames(header);
  const rows = body
    .filter((cells) => cells.some((cell) => cell.trim() !== ""))
    .map((cells) => Object.fromEntries(columns.map((column, index) => [column, cells[index]])));
  return { columns, rows };
}

function cleanName(name: string): string {
  return name
    .replace(/[\\/:*?"<>|\u0000-\u001f]+/g, "-")
    .replace(/^[\s.]+|[\s.]+$/g, "")
    .slice(0, MAX_NAME_LENGTH);
}

export function batchFileNames(pattern: string, rows: Record<string, string>[]): string[] {
  const digits = String(rows.length).length;
  const used = new Set<string>();
  return rows.map((row, index) => {
    const number = String(index + 1).padStart(digits, "0");
    const filled = pattern.replace(PLACEHOLDER, (placeholder, column: string) => row[column] ?? (column === "number" ? number : placeholder));
    const base = cleanName(filled) || number;
    let name = base;
    for (let copy = 2; used.has(name.toLowerCase()); copy++) name = `${base}-${copy}`;
    used.add(name.toLowerCase());
    return name;
  });
}
