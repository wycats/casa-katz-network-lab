#!/usr/bin/env node

import { Command } from "commander";
import { parse as parseCsv } from "csv-parse/sync";

import {
  formatLocalDateTime,
  parseLooseLocalDateTime,
  readText,
  writeText,
} from "@workspace/network";

interface AlertRecord {
  TIME?: string;
  "LOG TYPE"?: string;
  CONTENT?: string;
  __timeMs?: number | null;
  [key: string]: unknown;
}

function stripColumnNames(
  records: Record<string, unknown>[]
): Record<string, unknown>[] {
  return records.map((record) => {
    const out: Record<string, unknown> = {};
    for (const [k, v] of Object.entries(record)) {
      out[k.trim()] = v;
    }
    return out;
  });
}

const program = new Command();
program
  .name("omada-parse-site-alerts")
  .description("Parse Omada SiteAlert CSV into a timeline and summary")
  .argument("<input_csv>", "SiteAlert CSV")
  .option("--out-md <path>", "Write markdown timeline")
  .parse(process.argv);

const [inputCsv] = program.args as [string];
const opts = program.opts<{ outMd?: string }>();

const content = await readText(inputCsv);
const recordsRaw = parseCsv(content, {
  columns: true,
  skip_empty_lines: true,
  relax_column_count: true,
}) as Record<string, unknown>[];
const records = stripColumnNames(recordsRaw) as AlertRecord[];

// Parse + sort by TIME if present.
if (
  records.length > 0 &&
  Object.prototype.hasOwnProperty.call(records[0], "TIME")
) {
  for (const r of records) {
    const d = parseLooseLocalDateTime(r.TIME);
    r.__timeMs = d ? d.getTime() : null;
  }
  records.sort((a, b) => {
    if (a.__timeMs == null && b.__timeMs == null) return 0;
    if (a.__timeMs == null) return 1;
    if (b.__timeMs == null) return -1;
    return a.__timeMs - b.__timeMs;
  });
}

if (opts.outMd) {
  const md: string[] = [];
  const fileName = inputCsv.split("/").pop() ?? inputCsv;
  md.push(`# Site Alerts — ${fileName}`);
  md.push("");
  md.push(`Rows: **${String(records.length)}**`);
  md.push("");

  for (const row of records) {
    const typ = row["LOG TYPE"] ?? "";
    const contentValue = row.CONTENT ?? "";

    let t = row.TIME ?? "";
    const d = parseLooseLocalDateTime(t);
    if (d) t = formatLocalDateTime(d);

    md.push(`- ${t}: **${typ}** — ${contentValue}`);
  }

  await writeText(opts.outMd, md.join("\n") + "\n");
}

// Print LOG TYPE counts (roughly matches pandas value_counts output).
const counts = new Map<string, number>();
for (const row of records) {
  const typ = row["LOG TYPE"] ?? "";
  counts.set(typ, (counts.get(typ) ?? 0) + 1);
}

const sorted = Array.from(counts.entries()).sort((a, b) => b[1] - a[1]);
if (sorted.length > 0) {
  for (const [typ, count] of sorted) {
    console.log(`${typ}    ${String(count)}`);
  }
}
