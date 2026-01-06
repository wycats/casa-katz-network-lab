#!/usr/bin/env node

import { spawnSync } from "node:child_process";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

import { Command } from "commander";

import { writeText } from "@workspace/network";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

function run(cmd: string, args: string[]): void {
  const p = spawnSync(cmd, args, { stdio: "inherit" });
  if (p.status !== 0) {
    process.exitCode = p.status ?? 1;
    throw new Error(`Command failed: ${cmd} ${args.join(" ")}`);
  }
}

async function main(): Promise<void> {
  const program = new Command();
  program
    .name("omada-build-report")
    .description("Generate a single markdown report from Omada CSV exports")
    .requiredOption("--report-summary <path>", "Path to Report Summary CSV")
    .requiredOption("--site-alert <path>", "Path to SiteAlert CSV")
    .option("--out-dir <path>", "Output directory", "data/derived")
    .parse(process.argv);

  const opts = program.opts<{
    reportSummary: string;
    siteAlert: string;
    outDir: string;
  }>();
  const outDir = opts.outDir;

  run(process.execPath, [
    path.join(__dirname, "parse_report_summary.ts"),
    opts.reportSummary,
    "--out-json",
    path.join(outDir, "report_summary.json"),
    "--out-md",
    path.join(outDir, "report_summary.md"),
  ]);

  run(process.execPath, [
    path.join(__dirname, "parse_site_alerts.ts"),
    opts.siteAlert,
    "--out-md",
    path.join(outDir, "site_alerts.md"),
  ]);

  const indexPath = path.join(outDir, "index.md");
  await writeText(
    indexPath,
    [
      "# Casa Katz — Generated Reports",
      "",
      "- report_summary.md",
      "- site_alerts.md",
      "",
    ].join("\n")
  );

  console.log(`Wrote ${indexPath}`);
}

await main();
