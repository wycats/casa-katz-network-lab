# 1Password template for casa-katz-network-lab.
# Materialize gitignored `.env` (mode 0600) in one Touch ID prompt via:
#   ./scripts/bootstrap-env.sh
#
# To keep household-specific URLs, vault/item names, snapshots, and change logs in a
# separate private repo, place your real `.env.tpl` in that private repo and run:
#   NETWORK_LAB_DATA_DIR=/path/to/your-private-data-repo ./scripts/bootstrap-env.sh

OMADA_URL=https://192.168.1.10
OMADA_OPENAPI_CLIENT_ID={{ op://<vault>/<item>/client_id }}
OMADA_OPENAPI_CLIENT_SECRET={{ op://<vault>/<item>/client_secret }}
OMADA_SITE=Default
NETWORK_LAB_DATA_DIR=
