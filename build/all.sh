#!/usr/bin/env bash
# =============================================================================
# build/all.sh - Full validation and production build for the app and site
# =============================================================================
# Stops with a non-zero exit code if any stage fails.
#
# Usage:
#   ./build/all.sh              - tests, app, and static site
#   ./build/all.sh --skip-tests - skip tests
#
# Environment variables:
#   CARGO_BUILD_JOBS - limit test parallelism
# =============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
CYAN='\033[0;36m'
NC='\033[0m'

info()  { echo -e "${CYAN}[pipeline]${NC} $*"; }
error() { echo -e "${RED}[pipeline]${NC} $*"; }

# ---------------------------------------------------------------------------
# Argument parsing
# ---------------------------------------------------------------------------
SKIP_TESTS=false
while [[ $# -gt 0 ]]; do
    case "$1" in
        --skip-tests)
            SKIP_TESTS=true
            shift
            ;;
        --help|-h)
            echo "Usage: ./build/all.sh [--skip-tests]"
            exit 0
            ;;
        *)
            error "Unknown argument: $1"
            exit 1
            ;;
    esac
done

# ---------------------------------------------------------------------------
# Timer
# ---------------------------------------------------------------------------
PIPELINE_START=$(date +%s)

step_time() {
    local now
    now=$(date +%s)
    echo "$(( now - PIPELINE_START ))s"
}

# ---------------------------------------------------------------------------
# 1. Tests
# ---------------------------------------------------------------------------
if [ "${SKIP_TESTS}" = false ]; then
    info "═══════════════════════════════════════════════════"
    info "  Stage 1/3: TESTS"
    info "═══════════════════════════════════════════════════"
    echo ""

    "${SCRIPT_DIR}/test.sh"
    echo ""
    info "Tests completed ($(step_time))"
    echo ""
else
    info "Tests skipped (--skip-tests)"
    echo ""
fi

# ---------------------------------------------------------------------------
# 2. Web client build
# ---------------------------------------------------------------------------
info "═══════════════════════════════════════════════════"
info "  Stage 2/2: WEB"
info "═══════════════════════════════════════════════════"
echo ""

"${SCRIPT_DIR}/web.sh"
echo ""
info "Web build completed ($(step_time))"
echo ""

# ---------------------------------------------------------------------------
# Done
# ---------------------------------------------------------------------------
PIPELINE_END=$(date +%s)
TOTAL_TIME=$(( PIPELINE_END - PIPELINE_START ))

echo ""
info "═══════════════════════════════════════════════════"
info "  ✓ Pipeline completed in ${TOTAL_TIME}s"
info "═══════════════════════════════════════════════════"
