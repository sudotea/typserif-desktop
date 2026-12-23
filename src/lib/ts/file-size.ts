const KILOBYTE = 1024;
const LARGE_UNITS = ["MB", "GB", "TB"];

export function formatSize(bytes: number): string {
  if (bytes < KILOBYTE) return `${bytes} B`;
  if (bytes < KILOBYTE ** 2) return `${Math.round(bytes / KILOBYTE)} KB`;
  let size = bytes / KILOBYTE ** 2;
  let unit = 0;
  while (size >= KILOBYTE && unit < LARGE_UNITS.length - 1) {
    size /= KILOBYTE;
    unit += 1;
  }
  return `${Number(size.toFixed(1))} ${LARGE_UNITS[unit]}`;
}
