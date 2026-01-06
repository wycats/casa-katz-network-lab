#!/usr/bin/env node

import { Command } from "commander";
import xlsx from "xlsx";

import { writeJson, writeText } from "@workspace/network";

const program = new Command();
program
  .name("omada-parse-device-list")
  .description(
    "Parse Omada 'Device List' XLSX export to a normalized inventory JSON/markdown"
  )
  .argument("<input_xlsx>", "DeviceList XLSX export")
  .option("--out-json <path>", "Write normalized inventory to JSON")
  .option("--out-md <path>", "Write markdown inventory")
  .parse(process.argv);

const [inputXlsx] = program.args as [string];
const opts = program.opts<{ outJson?: string; outMd?: string }>();

const workbook = xlsx.readFile(inputXlsx);
const sheetName = workbook.SheetNames[0];
if (!sheetName) {
  throw new Error("No sheets found in workbook");
}
const sheet = workbook.Sheets[sheetName];
if (!sheet) {
  throw new Error(`Sheet "${sheetName}" not found`);
}
const rowsRaw = xlsx.utils.sheet_to_json<Record<string, unknown>>(sheet, {
  defval: null,
});

const keepCols = [
  "DEVICE NAME",
  "MODEL",
  "VERSION",
  "MAC ADDRESS",
  "IP ADDRESS",
  "STATUS",
  "UPLINK DEVICE",
  "UPLINK DEVICE PORT",
  "SPEED",
  "DUPLEX",
  "CLIENTS",
  "UPTIME",
] as const;

type DeviceRow = Partial<
  Record<(typeof keepCols)[number], string | number | null>
>;

function getStr(val: string | number | null | undefined): string {
  if (val == null) return "?";
  if (typeof val === "number") return String(val);
  return val;
}

const rows: DeviceRow[] = rowsRaw.map((r) => {
  const out: DeviceRow = {};
  for (const k of keepCols) {
    if (Object.prototype.hasOwnProperty.call(r, k)) {
      const v = r[k];
      out[k] = typeof v === "string" || typeof v === "number" ? v : null;
    }
  }
  return out;
});

if (opts.outJson) {
  await writeJson(opts.outJson, rows);
}

if (opts.outMd) {
  const md: string[] = [];
  const fileName = inputXlsx.split("/").pop() ?? inputXlsx;
  md.push(`# Device Inventory — ${fileName}`);
  md.push("");

  for (const r of rows) {
    const deviceName = getStr(r["DEVICE NAME"]);
    const model = getStr(r.MODEL);
    const ipAddress = getStr(r["IP ADDRESS"]);
    const status = getStr(r.STATUS);
    const macAddress = getStr(r["MAC ADDRESS"]);
    md.push(
      `- **${deviceName}** (${model}) — ${ipAddress} — ${status} — MAC ${macAddress}`
    );
  }

  await writeText(opts.outMd, md.join("\n") + "\n");
}

console.log(`Parsed ${String(rows.length)} devices`);
