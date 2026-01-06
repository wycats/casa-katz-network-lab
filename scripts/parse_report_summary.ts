#!/usr/bin/env node

import { Command } from "commander";
import { parse as parseCsv } from "csv-parse/sync";

import {
  readText,
  splitSections,
  writeJson,
  writeText,
} from "@workspace/network";

interface SectionData {
  columns: string[];
  rows: Record<string, string>[];
}

function sectionToRecords(section: {
  header: string;
  rows: string[];
}): SectionData {
  const text = [section.header, ...section.rows].join("\n");
  const records = parseCsv(text, {
    columns: true,
    skip_empty_lines: true,
    relax_column_count: true,
  }) as Record<string, string>[];
  const columns =
    records.length > 0 && records[0] ? Object.keys(records[0]) : [];
  return { columns, rows: records };
}

const program = new Command();
program
  .name("omada-parse-report-summary")
  .description(
    "Parse Omada 'Report Summary' export (multi-section CSV) into JSON and markdown"
  )
  .argument("<input_csv>", "Omada Report Summary CSV")
  .option("--out-json <path>", "Write parsed sections to JSON")
  .option("--out-md <path>", "Write a human-readable markdown summary")
  .parse(process.argv);

const [inputCsv] = program.args as [string];
const opts = program.opts<{ outJson?: string; outMd?: string }>();

const content = await readText(inputCsv);
const lines = content.split(/\r?\n/);
const sections = splitSections(lines);

const parsed: Record<string, SectionData> = {};
for (const section of sections) {
  parsed[section.name] = sectionToRecords(section);
}

if (opts.outJson) {
  await writeJson(opts.outJson, parsed);
}

if (opts.outMd) {
  const md: string[] = [];
  const fileName = inputCsv.split("/").pop() ?? inputCsv;
  md.push(`# Omada Report Summary — ${fileName}`);
  md.push("");

  const ov = parsed["overview Summary"];
  if (ov?.rows.length && ov.rows.length >= 1 && ov.rows[0]) {
    const r = ov.rows[0];
    md.push("## Overview");
    md.push(`- Total devices: **${r["total Devices"] ?? "n/a"}**`);
    md.push(
      `- Clients: **${r["total Clients"] ?? "n/a"}** ` +
        `(wired **${r["wired Clients"] ?? "n/a"}**, wireless **${
          r["wireless Clients"] ?? "n/a"
        }**)`
    );
    md.push(
      `- Total traffic: **${r["total Traffic"] ?? "n/a"}** ` +
        `(wired **${r["wired Traffic"] ?? "n/a"}**, wireless **${
          r["wireless Traffic"] ?? "n/a"
        }**)`
    );
    md.push("");
  }

  const ct = parsed["clientTraffic"];
  if (ct?.rows.length && ct.rows.length >= 1 && ct.rows[0]) {
    const r = ct.rows[0];
    md.push("## Wireless band distribution (clientTraffic section)");
    md.push(
      `- 2.4GHz clients: **${r["2.4G clients num"] ?? "n/a"}** (traffic **${
        r["2.4G clients traffic"] ?? "n/a"
      }**)`
    );
    md.push(
      `- 5GHz clients: **${r["5G clients num"] ?? "n/a"}** (traffic **${
        r["5G clients traffic"] ?? "n/a"
      }**)`
    );
    md.push(
      `- 6GHz clients: **${r["6G clients num"] ?? "n/a"}** (traffic **${
        r["6G clients traffic"] ?? "n/a"
      }**)`
    );
    md.push("");
  }

  await writeText(opts.outMd, md.join("\n") + "\n");
}

console.log(`Parsed ${String(sections.length)} sections from ${inputCsv}`);
