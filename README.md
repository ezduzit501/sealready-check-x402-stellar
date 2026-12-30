> **This is not the judged build.** The SealReady Check entry (DoraHacks build 57503) is
> **https://github.com/ezduzit501/sealready-check-x402**: the x402 pay-per-check API with 26 tests, a
> live demo and real testnet USDC settlements. This repo holds an earlier 48-line Soroban escrow
> prototype and its testnet deployment record (`contract.json`), kept for transparency only.

# SealReady Check via x402

Agents pay cents per eligibility check.

An AI agent pays a few cents per record-sealing eligibility check through an x402-style pay-per-call contract. Payment unlocks one check credit and leaves a receipt, no subscription, no account.

## Contract
- Network: Stellar testnet
- Contract ID: `CC5JONW5SB7QYJ5DAIZBVAK5TUB4AOCTWUMTAN24SMDEIO2ZIGGBQINB`
- Explorer: https://stellar.expert/explorer/testnet/contract/CC5JONW5SB7QYJ5DAIZBVAK5TUB4AOCTWUMTAN24SMDEIO2ZIGGBQINB
- Functions: deposit(from, amount, receipt_hash), release(amount), refund(amount), held(), paid(), receipts()

## Front end
One page in `public/index.html`. Open it, contract ID is shown, demo flow is deposit, receipt, release.

## Video
60-second demo file: `demo-60s.mp4`. Script in `VIDEO.md`. No YouTube or Vimeo link is claimed in this README. Video is optional for this hackathon.

## Honest scope
Testnet proof of concept built during Stellar Hacks: Full Orbit by James Hensley, Reclaimed Ventures. No real money, no facility, court, agency, or mainnet integration claimed.
## Who it is for

AI agents and agent builders who need a record-sealing eligibility screening paid per call, and people who want a cheap first screening before checking the official process. This is a screening tool, not legal advice. It does not file anything with any court or agency.

## How it works in this public repo

This public repo contains the Soroban check-credit escrow prototype and a one-page front end:

1. `deposit(from, amount, receipt_hash)` pulls value into the contract, records the last receipt hash and sender, and returns the receipt count.
2. `release(amount)` is admin authorized and forwards value to the beneficiary set at deployment.
3. `refund(amount)` is admin authorized and returns value to the last sender.
4. `held()`, `paid()`, and `receipts()` are public read-only totals.

Constructor: `__constructor(admin, token, beneficiary)`. Contract source is the one file `contracts/sealready-check-x402/src/lib.rs`. Front end source is `public/index.html`.

## Stellar testnet proof

Source: `contract.json` in this repo.

| Item | Value |
|---|---|
| Network | Stellar testnet |
| Contract ID | `CC5JONW5SB7QYJ5DAIZBVAK5TUB4AOCTWUMTAN24SMDEIO2ZIGGBQINB` |
| Explorer | https://stellar.expert/explorer/testnet/contract/CC5JONW5SB7QYJ5DAIZBVAK5TUB4AOCTWUMTAN24SMDEIO2ZIGGBQINB |
| Upload tx | `bdf53d94977c0775184b6b1a7a7cb03ea7298512876f2bb5b080aa8e1c06a081` |
| Deploy tx | `97603aa5b07d7115ca4912d3d3f7684149968da5d3eb1bd59e092db3d862c60f` |
| Deposit tx | `e4be8da3ee87043053e931db3c2e49f52697567c18f67d2e82fb920e26430a70` |
| Release tx | `b007fbf543b59f9c8a4f9c97332d90c9f1d64c7c338b60938c069f083d1c658a` |
| Receipts in `contract.json` | 1 |

No refund transaction is listed in `contract.json`. Refund exists in contract code and is not claimed as executed on testnet.

## Live link and full source disclosure

Live x402 demo: https://sealready-check-x402.vercel.app

Stated plainly for judges: that live demo is the stronger x402 API version, with pay-per-check screening at 0.02 USDC on Stellar testnet. This public repo does not contain the full source of that live API and MCP server. It contains the public Soroban check-credit contract prototype, its testnet proof above, and the one-page front end in `public/index.html`. Score the public source that is here, and treat the live API source as unfinished public disclosure until its repo is public and linked from the submission. The related private repo name is not linked here because judges cannot open a private repo.

## Organizer checklist

- Public repo: this repo is public. Full source in this repo is the contract prototype and front end listed above. Full live API source disclosure is unfinished, as stated above.
- README explains what, who, and how: see the sections above.
- Something runs on Stellar: yes, the testnet contract and transactions in the proof table.
- Clear run instructions: see "How to run" below.
- Live link: https://sealready-check-x402.vercel.app, with the source disclosure above.
- Video: `demo-60s.mp4` is in this repo. No YouTube or Vimeo link is claimed. Video is optional.
- Unfinished or mocked: live API source not in this public repo, testnet only, no real money, screening only, not legal advice, no court, agency, or mainnet integration, admin trusted for release and refund, only last sender and last receipt hash stored, and no test.rs behavior suite in this repo.

## How to run

Environment variables: none required to read the code, serve the front end, build the contract, or verify the proof. No secrets are needed. Do not put a secret key in this repo.

```bash
# Front end, from the repo root
python3 -m http.server --directory public 8000
# open http://localhost:8000

# Contract build and compile check
stellar contract build
cargo test
```

## Repo layout

```text
contracts/sealready-check-x402/src/lib.rs   Soroban check-credit contract
contract.json                               contract ID and testnet transaction hashes
public/index.html                           one-page front end
demo-60s.mp4                                60-second demo file
VIDEO.md                                    video script
```
