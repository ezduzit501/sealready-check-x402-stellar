# AGENTS.md: SealReady Check via x402, public prototype repo

For judges and coding agents verifying this Stellar Hacks: Full Orbit submission.

## How to run

Live x402 demo: https://sealready-check-x402.vercel.app

Local front end in this repo:

```bash
python3 -m http.server --directory public 8000
# open http://localhost:8000
```

Contract compile check:

```bash
stellar contract build
cargo test
```

Environment variables: none required. Do not add secrets, seed phrases, or private keys to this repo or to any command you run from it. Testnet only, no real money.

## Stellar proof

Stellar testnet contract `CC5JONW5SB7QYJ5DAIZBVAK5TUB4AOCTWUMTAN24SMDEIO2ZIGGBQINB` in this public repo, with upload, deploy, deposit, and release hashes in README.md and `contract.json`.

## Honest limits

Full source of the live x402 API and MCP server is not in this public repo. This repo is the Soroban check-credit prototype and front end. Testnet only, screening only, not legal advice, no court or mainnet integration, admin trusted, no refund tx claimed, no test.rs behavior suite.

## Video

Demo videos are optional for this hackathon. No YouTube or Vimeo link is claimed in this repo unless the README lists one. Any `demo-60s.mp4` file in the repo root is a local demo file, not a hosted video link.
