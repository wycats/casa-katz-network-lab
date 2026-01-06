import { mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";

export async function ensureParentDir(filePath: string): Promise<void> {
  const dir = path.dirname(filePath);
  await mkdir(dir, { recursive: true });
}

export async function readText(filePath: string): Promise<string> {
  return await readFile(filePath, { encoding: "utf8" });
}

export async function writeText(filePath: string, text: string): Promise<void> {
  await ensureParentDir(filePath);
  await writeFile(filePath, text, { encoding: "utf8" });
}

export async function writeJson(
  filePath: string,
  data: unknown
): Promise<void> {
  // JSON does not support NaN/Infinity; normalize to null.
  const json = JSON.stringify(
    data,
    (_key, value: unknown) => {
      if (typeof value === "number" && !Number.isFinite(value)) return null;
      return value;
    },
    2
  );
  await writeText(filePath, json + "\n");
}

interface Section {
  name: string;
  header: string;
  rows: string[];
}

export function splitSections(lines: string[]): Section[] {
  const sections: Section[] = [];
  let i = 0;

  while (i < lines.length) {
    const name = (lines[i] ?? "").trim();
    if (!name) {
      i += 1;
      continue;
    }

    if (i + 1 >= lines.length) break;

    const header = (lines[i + 1] ?? "").trim();
    const rows: string[] = [];
    let j = i + 2;
    while (j < lines.length && (lines[j] ?? "").trim() !== "") {
      const line = lines[j];
      if (line !== undefined) {
        rows.push(line);
      }
      j += 1;
    }

    sections.push({ name, header, rows });
    i = j + 1;
  }

  return sections;
}

export function formatLocalDateTime(date: Date): string {
  const pad2 = (n: number): string => String(n).padStart(2, "0");
  return (
    `${String(date.getFullYear())}-${pad2(date.getMonth() + 1)}-${pad2(
      date.getDate()
    )} ` +
    `${pad2(date.getHours())}:${pad2(date.getMinutes())}:${pad2(
      date.getSeconds()
    )}`
  );
}

export function parseLooseLocalDateTime(value: unknown): Date | null {
  if (value == null) return null;
  const s = typeof value === "string" ? value.trim() : "";
  if (!s) return null;

  // Common Omada export formats:
  // - "YYYY-MM-DD HH:MM:SS AM"
  // - "YYYY-MM-DD HH:MM:SS"
  const regex =
    /^([0-9]{4})-([0-9]{2})-([0-9]{2}) ([0-9]{2}):([0-9]{2}):([0-9]{2})(?: (AM|PM))?$/i;
  const m = regex.exec(s);
  if (m) {
    const year = Number(m[1]);
    const month = Number(m[2]);
    const day = Number(m[3]);
    let hour = Number(m[4]);
    const minute = Number(m[5]);
    const second = Number(m[6]);
    const ampm = m[7]?.toUpperCase();

    if (ampm === "AM") {
      if (hour === 12) hour = 0;
    } else if (ampm === "PM") {
      if (hour !== 12) hour += 12;
    }

    return new Date(year, month - 1, day, hour, minute, second);
  }

  // Common Omada export format: "YYYY-MM-DD HH:MM:SS"
  // JS Date parsing is inconsistent here, so normalize to ISO-ish.
  const isoCandidate = s.includes("T") ? s : s.replace(" ", "T");
  const ms = Date.parse(isoCandidate);
  if (Number.isNaN(ms)) return null;
  return new Date(ms);
}
