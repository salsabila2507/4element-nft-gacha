# 4Element NFT Gacha

Solana-native NFT gacha game with randomized elemental characters, staking mechanics, and fuse gameplay.

## Overview

- **888 total NFTs** across 4 elemental types (Fire, Water, Earth, Air)
- **6 rarity tiers**: Common, Uncommon, Rare, Epic, Legendary, Mythic
- **Gameplay mechanics**: Mint → Stake → Fuse
- **Token**: $4ELM for staking rewards
- **Deployment**: Solana mainnet

## Project Structure

```
4element-nft-gacha/
├── programs/
│   └── four-element/
│       └── src/
│           └── lib.rs          # Main smart contract
├── frontend/                    # Next.js frontend (TBA)
├── metadata/                    # NFT metadata JSON files (888 NFTs)
├── Cargo.toml
└── README.md
```

## Smart Contract

**File:** `programs/four-element/src/lib.rs`

### Functions

1. **initialize_game()** - Set up game state (supply, pricing)
2. **mint_nft()** - Mint randomized NFT ($5-10 USD, 0.06-0.12 SOL)
3. **stake_nft()** - Lock NFT to earn $4ELM rewards
4. **unstake_nft()** - Unlock NFT and claim rewards
5. **fuse_nft()** - Combine 2 NFTs of same rarity → 1 higher rarity

### Rarity & APY

- Common: 1% APY
- Uncommon: 2% APY
- Rare: 3% APY
- Epic: 5% APY
- Legendary: 7% APY
- Mythic: 10% APY

### Fuse Mechanic

- 2x Common → 1x Uncommon (burn both)
- 2x Uncommon → 1x Rare
- ... up to Legendary
- Cannot fuse Mythic

## Setup (Local Development)

```bash
# Install Anchor CLI
curl -sSfL https://release.anza.dev/anchor/install.sh | bash

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build contract
anchor build

# Test (devnet)
anchor test
```

## Deployment

```bash
# Build for mainnet
anchor build --release

# Deploy
anchor deploy --provider.cluster mainnet-beta
```

## Frontend

**Technology**: Next.js + React + Phantom wallet

**Features**:
- Wallet connection
- Mint UI (whitelist/public)
- NFT gallery
- Staking dashboard
- Fuse interface
- Leaderboard (v2)

*(Frontend code TBA)*

## Metadata

888 NFT metadata files (JSON) stored on Arweave via MetaPlex.

**Structure**:
```json
{
  "name": "Fire Warrior #001",
  "symbol": "4ELM",
  "description": "4Element NFT Gacha Character",
  "image": "https://arweave.net/...",
  "attributes": [
    { "trait_type": "Element", "value": "Fire" },
    { "trait_type": "Rarity", "value": "Rare" },
    { "trait_type": "Level", "value": "3" }
  ]
}
```

## Token ($4ELM)

**SPL Token** for staking rewards and governance.

- Supply: TBD (minted on demand based on staking)
- Decimal: 6
- Used for: Staking rewards, future governance

## Timeline

- **Week 1 (Apr 15-21)**: Contract scaffold + metadata setup
- **Week 2 (Apr 22-28)**: Frontend build + contract refinement
- **Week 3 (Apr 29-May 4)**: Mainnet deployment + testing
- **Week 4 (May 5-11)**: Launch + Colosseum submission

## Status

- ✅ Smart contract skeleton
- ⏳ Frontend (in progress)
- ⏳ Metadata generation (in progress)
- ⏳ Mainnet deployment

## Contact

GitHub: github.com/salsabila2507
