#!/usr/bin/env bash
set -euo pipefail

# Read configuration from Home Assistant options
CONFIG_PATH="/data/options.json"

# Extract configuration values
OMADA_URL=$(jq -r '.omada_url' "$CONFIG_PATH")
OMADA_CLIENT_ID=$(jq -r '.omada_client_id' "$CONFIG_PATH")
OMADA_CLIENT_SECRET=$(jq -r '.omada_client_secret' "$CONFIG_PATH")
OUTPUT_DIRECTORY=$(jq -r '.output_directory' "$CONFIG_PATH")

# Export environment variables for the reporter
export OMADA_URL
export OMADA_OPENAPI_CLIENT_ID="$OMADA_CLIENT_ID"
export OMADA_OPENAPI_CLIENT_SECRET="$OMADA_CLIENT_SECRET"

# Create output directory if it doesn't exist
mkdir -p "$OUTPUT_DIRECTORY"

# Generate dated filename
TIMESTAMP=$(date +%Y-%m-%d-%H%M)
REPORT_FILE="${OUTPUT_DIRECTORY}/${TIMESTAMP}-report.md"

# Run the network reporter (markdown output for now; JSON support coming in future)
echo "Generating network report..."
network-reporter omada report > "$REPORT_FILE"

echo "Report saved to: $REPORT_FILE"
