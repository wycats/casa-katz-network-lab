#!/usr/bin/env bash
#
# update_omada_spec.sh - Fetch Omada OpenAPI spec and regenerate client
#
# Fetches the OpenAPI spec from the Omada controller, saves it to
# openapi/omada.json, and regenerates the progenitor client code.
#
# Environment:
#   OMADA_URL - Base URL of the Omada controller (loaded from .env if present)
#
# Usage:
#   ./scripts/update_omada_spec.sh
#   ./scripts/update_omada_spec.sh --help

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

usage() {
    cat <<EOF
Usage: $(basename "$0") [OPTIONS]

Regenerate the progenitor client from the Omada OpenAPI spec.

The OpenAPI spec must be manually downloaded and placed at openapi/omada.json.
Download it from:
  - Omada Controller UI: Settings → OpenAPI → Download OpenAPI Specification
  - TP-Link Developer Portal: https://www.tp-link.com/developer/

OPTIONS:
    -h, --help      Show this help message
    -n, --dry-run   Show what would be done without making changes
    -v, --verbose   Enable verbose output

EXAMPLES:
    $(basename "$0")
    $(basename "$0") --dry-run
EOF
}

log_info() {
    echo -e "${GREEN}[INFO]${NC} $*"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $*"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $*" >&2
}

# Parse arguments
DRY_RUN=false
VERBOSE=false

while [[ $# -gt 0 ]]; do
    case $1 in
        -h|--help)
            usage
            exit 0
            ;;
        -n|--dry-run)
            DRY_RUN=true
            shift
            ;;
        -v|--verbose)
            VERBOSE=true
            shift
            ;;
        *)
            log_error "Unknown option: $1"
            usage
            exit 1
            ;;
    esac
done

cd "$PROJECT_ROOT"

SPEC_FILE="openapi/omada.json"
SPEC_URL="https://use1-omada-northbound.tplinkcloud.com/v3/api-docs/00%20All"

log_info "Spec URL: ${SPEC_URL}"
log_info "Output file: ${SPEC_FILE}"

if $DRY_RUN; then
    log_warn "Dry run mode - no changes will be made"
    echo ""
    echo "Would execute:"
    echo "  1. Fetch spec from ${SPEC_URL}"
    echo "  2. cargo run -p omada-openapi-gen"
    echo "  3. cargo check -p omada-openapi"
    exit 0
fi

# Step 1: Fetch the OpenAPI spec from TP-Link cloud
log_info "Fetching OpenAPI spec from TP-Link cloud..."
HTTP_CODE=$(curl -sSL -w "%{http_code}" "${SPEC_URL}" -o "${SPEC_FILE}")

if [[ "$HTTP_CODE" != "200" ]]; then
    log_error "Failed to fetch spec (HTTP $HTTP_CODE)"
    exit 1
fi

# Validate it's JSON
if ! head -1 "${SPEC_FILE}" | grep -q '^{'; then
    log_error "Downloaded file is not valid JSON"
    log_error "Content: $(head -5 "${SPEC_FILE}")"
    exit 1
fi

log_info "Saved spec to ${SPEC_FILE} ($(wc -c < "${SPEC_FILE}") bytes)"

# Step 2: Regenerate the client
log_info "Regenerating progenitor client..."
cargo run -p omada-openapi-gen

# Step 3: Verify compilation
log_info "Verifying compilation..."
cargo check -p omada-openapi

log_info "Done! OpenAPI spec updated and client regenerated successfully."
