#!/usr/bin/env bash
# Derive the update channel and public key for this build from the update signing key
# (WINC_UPDATE_PRIVATE_KEY, the repository secret DIFFER_UPDATE_PRIVATE_KEY).
#
# A tag build requires the key: a release signed with any other key cannot be installed by the
# copies already in use. A build that is not published, where the secret is absent, uses a
# throwaway key so the packaging and signing steps still run.
set -euo pipefail
cd "$(dirname "$0")/../.."
if [[ -z "${WINC_UPDATE_PRIVATE_KEY:-}" ]]; then
  if [[ "${GITHUB_REF:-}" == refs/tags/* ]]; then
    echo "::error::the repository secret DIFFER_UPDATE_PRIVATE_KEY is not set; see release/README.md"
    exit 1
  fi
  echo "::warning::DIFFER_UPDATE_PRIVATE_KEY is not set; this build is signed with a throwaway update key and cannot update or be updated"
  WINC_UPDATE_PRIVATE_KEY="$(node -e 'console.log(require("node:crypto").randomBytes(32).toString("base64"))')"
  export WINC_UPDATE_PRIVATE_KEY
  if [[ -n "${GITHUB_ENV:-}" ]]; then echo "THROWAWAY_UPDATE_KEY=$WINC_UPDATE_PRIVATE_KEY" >> "$GITHUB_ENV"; fi
fi
node release/common/config.mjs
