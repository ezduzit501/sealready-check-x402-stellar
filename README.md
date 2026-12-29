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
60-second demo script in `VIDEO.md`.

## Honest scope
Testnet proof of concept built during Stellar Hacks: Full Orbit by James Hensley, Reclaimed Ventures. No real money, no facility, court, agency, or mainnet integration claimed.
